//! Installing plugins: the list anyone can add theirs to (a `registry.json` in rivetsoft/plugins), and
//! putting a plugin in the person's folder or taking it out again. Everything here downloads or
//! touches the disk, so it's called from a thread or the command line, never from a frame.
//!
//! Every release of a listed plugin is pinned in the list: its version, its archive and the
//! archive's SHA-256, newest first, and the oldest version of each app it runs on. Each one is
//! reviewed before it's added, and an update is a new release at the top. Beside the list,
//! `revoked.json` names releases that turned out to be harmful: an installed one is turned off and
//! stays off, and none is offered again. Installing never turns a plugin on.
//!
//! Two lists use this: the apps' (`apps/registry.json`, [Store::apps]) and Rivet Shell's
//! (`shell/registry.json`), which the shell sets up with its own folder and its own check of
//! what it installs. Both are read from the marketplace index (`index.json` in rivetsoft/plugins:
//! every listing of both lists, each with the list it's from and the apps it's for), and from
//! the list itself when the index can't be had.

use rivet_i18n::t;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::manifest::{Manifest, Permission, Requires};

/// The marketplace index: every listing of the apps' list and Rivet Shell's, in one file.
pub const INDEX: &str = "https://raw.githubusercontent.com/rivetsoft/plugins/main/index.json";

/// The biggest download taken: a plugin is a script or a small program.
const MAX_BYTES: &str = "33554432";

/// A plugin's cover, as rivetsoft/plugins holds every listing to: a PNG or WebP of exactly this
/// size, no bigger than this.
pub const COVER_SIZE: (u32, u32) = (1280, 720);
pub const COVER_MAX_BYTES: usize = 1024 * 1024;

/// How long a cover is kept before it's read again.
const COVER_KEPT: std::time::Duration = std::time::Duration::from_secs(7 * 24 * 3600);

/// One release of a listed plugin, as pinned in the list.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Release {
    /// The same text as `version=` in its plugin.conf.
    pub version: String,
    /// A `.tar.gz` with the plugin's folder (or its files) in it, and that archive's checksum.
    pub download: String,
    pub sha256: String,
    /// The oldest version of an app it runs on, for each app that has one
    /// (`"min_versions": {"notes": "0.8.0"}`).
    pub min_versions: Vec<(String, String)>,
    /// The oldest version it runs on of any app without one of its own (Rivet Shell's list's
    /// `min_version`). Empty: any.
    pub min_version: String,
    /// The first version of an app it doesn't run on, for each app that has one
    /// (`"below_versions": {"notes": "2.0.0"}`), as `app.notes=>=0.8.0, <2.0.0` says.
    pub below_versions: Vec<(String, String)>,
    /// The same for any app without one of its own (Rivet Shell's list's `below_version`).
    pub below_version: String,
    /// The plugin API it speaks (`api=` in its plugin.conf); 1 when the list doesn't say.
    pub api: u32,
    /// Where its detached signature is, kept for when releases are signed (docs/extensions.md,
    /// Packages). Nothing checks it yet.
    pub signature: String,
}

impl Release {
    /// The oldest version of this app it runs on (empty: any).
    pub fn min_for(&self, app: &str) -> &str {
        self.min_versions.iter().find(|(a, _)| a == app).map(|(_, v)| v.as_str()).unwrap_or(&self.min_version)
    }

    /// The first version of this app it doesn't run on (empty: none).
    pub fn below_for(&self, app: &str) -> &str {
        self.below_versions.iter().find(|(a, _)| a == app).map(|(_, v)| v.as_str()).unwrap_or(&self.below_version)
    }

    /// Does it run on every one of these apps, at these versions, and speak a plugin API this
    /// crate does?
    pub fn runs_on(&self, have: &[(&str, &str)]) -> bool {
        self.api <= crate::API
            && have.iter().all(|(app, v)| {
                let (min, below) = (self.min_for(app), self.below_for(app));
                (min.is_empty() || at_most(min, v)) && (below.is_empty() || !at_most(below, v))
            })
    }
}

/// One plugin in the list.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Listing {
    /// The folder it's installed as.
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    /// Where its source is, for anyone who wants to read it first.
    pub homepage: String,
    pub license: String,
    /// The apps it adds to (`notes`, `edit`, `files`); empty in Rivet Shell's list.
    pub apps: Vec<String>,
    /// What a list or a marketplace shows before it's installed, each optional, as its
    /// plugin.conf has them: who publishes it (an id), where its source is, its icon and
    /// screenshots (https addresses, a screenshot with its caption), its categories and tags, and
    /// what it may see and change.
    pub publisher: String,
    pub repository: String,
    pub icon: String,
    pub screenshots: Vec<(String, String)>,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub permissions: Vec<Permission>,
    /// Its cover, the picture shown for it: the address of a 1280×720 PNG or WebP (https, or
    /// file:// in a list on this computer). Empty when its listing has none it could use.
    pub cover: String,
    /// Its releases, newest first.
    pub releases: Vec<Release>,
    /// The app it needs (`"requires": {"program": "rivet-ftp", "name": "Rivet FTP"}`).
    pub requires: Option<Requires>,
    /// One of Rivetsoft's: its homepage is its folder in rivetsoft/plugins.
    pub official: bool,
    /// The release that would be installed (see [choose]): its version, archive and checksum.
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
    pub fn covers(&self, id: &str, version: &str) -> bool {
        self.id == id && (self.versions.is_empty() || self.versions.iter().any(|v| v == version))
    }
}

/// An id is a folder name and part of a setting's key: small letters, digits, `-` and `_`,
/// starting with a letter or digit.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_') && id.starts_with(|c: char| c.is_ascii_alphanumeric())
}

/// An address that will be read: https, or for a list read from a file on this computer, a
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

fn version_ok(v: &str) -> bool {
    v.is_empty() || (v.chars().all(|c| c.is_ascii_digit() || c == '.') && numbers(v).is_some())
}

/// One release from the list, or None when it isn't one that would be installed.
fn parse_release(r: &serde_json::Value, local: bool) -> Option<Release> {
    let f = |k: &str| r.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    let per_app = |k: &str| -> Vec<(String, String)> { r.get(k).and_then(|m| m.as_object()).into_iter().flatten().map(|(k, v)| (k.trim().to_string(), v.as_str().unwrap_or("").trim().to_string())).collect() };
    let api = match r.get("api") {
        None => 1,
        Some(a) => a.as_u64().and_then(|a| u32::try_from(a).ok()).unwrap_or(u32::MAX),
    };
    let signature = Some(f("signature")).filter(|s| address_ok(s, local)).unwrap_or_default();
    let rel = Release { version: f("version"), download: f("download"), sha256: f("sha256").to_lowercase(), min_version: f("min_version"), min_versions: per_app("min_versions"), below_version: f("below_version"), below_versions: per_app("below_versions"), api, signature };
    let sum_ok = rel.sha256.len() == 64 && rel.sha256.chars().all(|c| c.is_ascii_hexdigit());
    let each_ok = |all: &[(String, String)]| all.iter().all(|(a, v)| valid_id(a) && !v.is_empty() && version_ok(v));
    let min_ok = version_ok(&rel.min_version) && version_ok(&rel.below_version) && each_ok(&rel.min_versions) && each_ok(&rel.below_versions);
    let download_ok = address_ok(&rel.download, local) && rel.download.ends_with(".tar.gz");
    (!rel.version.is_empty() && rel.version.chars().count() <= 40 && download_ok && sum_ok && min_ok).then_some(rel)
}

/// `program|Name` from a listing's `requires`, as a plugin.conf has it.
fn requires(q: &serde_json::Value) -> Option<Requires> {
    let g = |k: &str| q.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    let program = g("program");
    if program.is_empty() || program.contains(['/', ' ']) {
        return None;
    }
    let name = Some(g("name")).filter(|n| !n.is_empty()).unwrap_or_else(|| program.clone());
    Some(Requires { program, name })
}

/// The list from its JSON, with every release it pins. `official_home` is the address an
/// official plugin's folder is under. A listing with an id that isn't a folder name, or no
/// release that could be installed, is left out rather than failing the rest; so is a release
/// that isn't usable.
pub fn parse(text: &str, local: bool, official_home: &str) -> Result<Vec<Listing>, String> {
    parse_list(text, local, official_home, "")
}

/// [parse], for one list of the marketplace index: a listing that names another list (`"list":
/// "shell"` when this is the apps') is left out. A listing that names none is this list's, so a
/// list's own file reads the same.
pub fn parse_list(text: &str, local: bool, official_home: &str, list: &str) -> Result<Vec<Listing>, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|_| t!("list-unreadable").to_string())?;
    let rows = v.get("plugins").and_then(|p| p.as_array()).ok_or(t!("list-unreadable"))?;
    let mut out: Vec<Listing> = Vec::new();
    for r in rows {
        if !list.is_empty() && r.get("list").is_some_and(|l| l.as_str() != Some(list)) {
            continue;
        }
        let f = |k: &str| r.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
        let mut releases: Vec<Release> = Vec::new();
        for rel in r.get("releases").and_then(|x| x.as_array()).into_iter().flatten().filter_map(|x| parse_release(x, local)) {
            if !releases.iter().any(|o| o.version == rel.version) {
                releases.push(rel);
            }
        }
        let homepage = Some(f("homepage")).filter(|h| h.starts_with("https://")).unwrap_or_default();
        let apps = r.get("apps").and_then(|x| x.as_array()).into_iter().flatten().filter_map(|x| x.as_str()).map(|a| a.trim().to_string()).filter(|a| valid_id(a)).collect();
        let official = !official_home.is_empty() && homepage.strip_prefix(official_home).is_some_and(|rest| rest == f("id"));
        let words = |k: &str| -> Vec<String> { r.get(k).and_then(|x| x.as_array()).into_iter().flatten().filter_map(|x| x.as_str()).map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).collect() };
        let link = |k: &str| Some(f(k)).filter(|u| u.starts_with("https://")).unwrap_or_default();
        let cover = Some(f("cover")).filter(|u| address_ok(u, local) && cover_name_ok(u)).unwrap_or_default();
        let screenshots = r.get("screenshots").and_then(|x| x.as_array()).into_iter().flatten().filter_map(|s| {
            let g = |k: &str| s.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            g("url").starts_with("https://").then(|| (g("url"), g("caption")))
        });
        let l = Listing {
            id: f("id"),
            name: f("name"),
            description: f("description"),
            author: f("author"),
            homepage,
            license: f("license"),
            apps,
            publisher: Some(f("publisher")).filter(|p| valid_id(p)).unwrap_or_default(),
            repository: link("repository"),
            icon: link("icon"),
            screenshots: screenshots.collect(),
            categories: words("categories").into_iter().filter(|c| crate::manifest::CATEGORIES.contains(&c.as_str())).collect(),
            tags: words("tags"),
            permissions: words("permissions").iter().filter_map(|p| Permission::parse(p)).collect(),
            cover,
            releases,
            requires: r.get("requires").and_then(requires),
            official,
            ..Default::default()
        };
        if valid_id(&l.id) && !l.name.is_empty() && !l.releases.is_empty() && !out.iter().any(|o| o.id == l.id) {
            out.push(l);
        }
    }
    out.sort_by_key(|l| l.name.to_lowercase());
    Ok(out)
}

/// A cover's address ends in `.png` or `.webp`.
fn cover_name_ok(url: &str) -> bool {
    let u = url.to_ascii_lowercase();
    u.ends_with(".png") || u.ends_with(".webp")
}

/// Whether these bytes are a cover: a PNG or WebP of exactly [COVER_SIZE], at most
/// [COVER_MAX_BYTES], from its header.
pub fn cover_ok(b: &[u8]) -> bool {
    if b.len() > COVER_MAX_BYTES || b.len() < 30 {
        return false;
    }
    let be = |at: usize| u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
    let le16 = |at: usize| u16::from_le_bytes([b[at], b[at + 1]]) as u32;
    let le24 = |at: usize| b[at] as u32 | (b[at + 1] as u32) << 8 | (b[at + 2] as u32) << 16;
    let size = if b.starts_with(b"\x89PNG\r\n\x1a\n") && &b[12..16] == b"IHDR" {
        Some((be(16), be(20)))
    } else if &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        match &b[12..16] {
            b"VP8X" => Some((1 + le24(24), 1 + le24(27))),
            b"VP8 " => Some((le16(26) & 0x3fff, le16(28) & 0x3fff)),
            b"VP8L" if b[20] == 0x2f => {
                let bits = u32::from_le_bytes([b[21], b[22], b[23], b[24]]);
                Some((1 + (bits & 0x3fff), 1 + ((bits >> 14) & 0x3fff)))
            }
            _ => None,
        }
    } else {
        None
    };
    size == Some(COVER_SIZE)
}

/// A short, steady name for an address, so a cover's file changes when its address does.
fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

/// The release to install from a listing: the newest that runs on each of these apps at these
/// versions (`[("shell", "0.8.0")]`) and hasn't been taken back.
pub fn choose<'a>(l: &'a Listing, have: &[(&str, &str)], revoked: &[Revocation]) -> Option<&'a Release> {
    l.releases.iter().find(|r| r.runs_on(have) && !revoked.iter().any(|x| x.covers(&l.id, &r.version)))
}

/// Each listing with the release that would be installed filled in; a listing with none is left out.
pub fn chosen(list: Vec<Listing>, have: &[(&str, &str)], revoked: &[Revocation]) -> Vec<Listing> {
    list.into_iter()
        .filter_map(|l| {
            let r = choose(&l, have, revoked)?.clone();
            Some(Listing { version: r.version, download: r.download, sha256: r.sha256, ..l })
        })
        .collect()
}

/// The revocations from their JSON. A row without an id or a reason is left out.
pub fn parse_revoked(text: &str) -> Result<Vec<Revocation>, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|_| t!("revoked-unreadable").to_string())?;
    let rows = v.get("revoked").and_then(|p| p.as_array()).ok_or(t!("revoked-unreadable"))?;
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

/// The listing a newer version of an installed plugin is in. Versions are compared as text: the
/// release chosen from the list is the authority, so anything other than it is behind it.
pub fn update<'a>(id: &str, version: &str, list: &'a [Listing]) -> Option<&'a Listing> {
    list.iter().find(|l| l.id == id && !l.version.is_empty() && l.version != version)
}

/// What checks a plugin before it's installed: its id, the folder it's unpacked in and its
/// plugin.conf's text. The version its plugin.conf names, or why it can't be installed.
pub type Check<'a> = &'a dyn Fn(&str, &Path, &str) -> Result<String, String>;

/// A list and the folder what's installed from it goes in.
#[derive(Clone, Debug)]
pub struct Store {
    /// The list's name in the marketplace index: `apps` or `shell`.
    pub name: &'static str,
    /// The marketplace index's address, read first. Empty: only the list is read.
    pub index: String,
    /// The list's address, read when the index can't be; its revocations are beside it.
    pub list: String,
    /// The variable that points at another list (a file or an address), for checks and for an
    /// author trying a listing before proposing it. Its revocations are `revoked.json` beside it.
    pub env: &'static str,
    /// Where plugins are installed.
    pub dir: PathBuf,
    /// Where the last revocations read are kept, so a plugin stays off while offline.
    pub kept: PathBuf,
    /// The address an official plugin's folder is under.
    pub official_home: String,
    /// Where listings' covers are kept once read, so they show offline.
    pub covers: PathBuf,
    /// The one app the list is for, for a person ("Rivet Shell"); None for the apps' list.
    pub for_whom: Option<String>,
    /// Sent with each download.
    pub agent: String,
}

impl Store {
    /// The apps' list: `apps/registry.json` in rivetsoft/plugins, installed into
    /// `~/.local/share/rivet-plugins`. `RIVET_PLUGINS_REGISTRY` reads another.
    pub fn apps() -> Store {
        Store {
            name: "apps",
            index: INDEX.into(),
            list: "https://raw.githubusercontent.com/rivetsoft/plugins/main/apps/registry.json".into(),
            env: "RIVET_PLUGINS_REGISTRY",
            dir: crate::places::user_dir(),
            kept: rivet_xdg::places::state_home().join("rivet-plugins/revoked.json"),
            official_home: "https://github.com/rivetsoft/plugins/tree/main/apps/plugins/".into(),
            covers: rivet_xdg::places::cache_home().join("rivet-plugins/covers"),
            for_whom: None,
            agent: concat!("rivet-ext/", env!("CARGO_PKG_VERSION")).into(),
        }
    }

    /// Where the list comes from: the variable, else the published one. True when it's a file
    /// on this computer.
    pub fn source(&self) -> (String, bool) {
        let from = std::env::var(self.env).ok().filter(|s| !s.is_empty()).unwrap_or_else(|| self.list.clone());
        let local = !from.contains("://");
        (from, local)
    }

    /// The revocations last read (none when they never have been).
    pub fn revoked(&self) -> Vec<Revocation> {
        std::fs::read_to_string(&self.kept).ok().and_then(|t| parse_revoked(&t).ok()).unwrap_or_default()
    }

    fn keep_revoked(&self, list: &[Revocation]) {
        let rows: Vec<serde_json::Value> = list.iter().map(|r| serde_json::json!({ "id": r.id, "versions": r.versions, "reason": r.reason })).collect();
        let text = serde_json::to_string_pretty(&serde_json::json!({ "revoked": rows })).unwrap_or_default();
        if std::fs::read_to_string(&self.kept).ok().as_deref() == Some(text.as_str()) {
            return;
        }
        if let Some(dir) = self.kept.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = self.kept.with_extension("json.new");
        if std::fs::write(&tmp, &text).is_ok() {
            let _ = std::fs::rename(&tmp, &self.kept);
        }
    }

    /// Read the revocations beside the list and keep them. None when they can't be read just
    /// now (then the ones kept before still count). A list on this computer with no
    /// `revoked.json` beside it takes nothing back.
    pub fn check_revoked(&self) -> Option<Vec<Revocation>> {
        let (from, local) = self.source();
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
            self.get(&at)?
        };
        let list = parse_revoked(&text).ok()?;
        self.keep_revoked(&list);
        Some(list)
    }

    /// The list, from the network (or the file or address in the variable), each listing with
    /// the release that runs on these apps (see [choose]). The revocations beside it are read too.
    pub fn fetch(&self, have: &[(&str, &str)]) -> Result<Vec<Listing>, String> {
        let (from, local) = self.source();
        let text = if local {
            std::fs::read_to_string(&from).map_err(|e| t!("cant-read", path = from.as_str(), error = e.to_string()))?
        } else {
            // The index first; the list itself when the index can't be had. A list named in the
            // variable is read as it is.
            let index = Some(&self.index).filter(|i| !i.is_empty() && from == self.list);
            index.and_then(|i| self.get(i)).filter(|t| parse_list(t, false, &self.official_home, self.name).is_ok()).or_else(|| self.get(&from)).ok_or(t!("no-list"))?
        };
        let list = parse_list(&text, local, &self.official_home, self.name)?;
        let revoked = self.check_revoked().unwrap_or_else(|| self.revoked());
        Ok(chosen(list, have, &revoked))
    }

    /// Is this folder one installed here, so it can be removed or updated?
    pub fn removable(&self, dir: &Path) -> bool {
        dir.parent() == Some(self.dir.as_path())
    }

    /// Why an installed plugin is turned off for good, if it is: only one installed here, and
    /// only the version taken back.
    pub fn revoked_why<'a>(&self, id: &str, version: &str, dir: &Path, list: &'a [Revocation]) -> Option<&'a str> {
        if !self.removable(dir) {
            return None;
        }
        list.iter().find(|r| r.covers(id, version)).map(|r| r.reason.as_str())
    }

    /// A listing's cover as a file on this computer: the one kept, while it's under a week old,
    /// else read again from its address (at most [COVER_MAX_BYTES]) and kept. One that isn't a
    /// 1280×720 PNG or WebP is never kept. Offline, the one kept before, however old; None when
    /// there's none. Called from a thread: it may download.
    pub fn cover(&self, l: &Listing) -> Option<PathBuf> {
        if l.cover.is_empty() || !valid_id(&l.id) {
            return None;
        }
        if let Some(path) = l.cover.strip_prefix("file://") {
            let path = PathBuf::from(path);
            return std::fs::read(&path).ok().filter(|b| cover_ok(b)).map(|_| path);
        }
        let ext = if l.cover.to_ascii_lowercase().ends_with(".webp") { "webp" } else { "png" };
        let kept = self.covers.join(format!("{}-{:016x}.{ext}", l.id, hash(&l.cover)));
        let age = std::fs::metadata(&kept).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        if age.is_some_and(|a| a < COVER_KEPT) {
            return Some(kept);
        }
        let _ = std::fs::create_dir_all(&self.covers);
        let tmp = kept.with_extension(format!("{ext}.new"));
        let got = self.curl().args(["--max-time", "30", "--max-filesize"]).arg(COVER_MAX_BYTES.to_string()).arg("-o").arg(&tmp).arg(&l.cover).stdout(Stdio::null()).status().is_ok_and(|s| s.success());
        if got && std::fs::read(&tmp).is_ok_and(|b| cover_ok(&b)) && std::fs::rename(&tmp, &kept).is_ok() {
            // The listing's cover before this one is no longer needed.
            let mine = kept.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            for e in std::fs::read_dir(&self.covers).into_iter().flatten().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if name != mine && name.rsplit_once('-').is_some_and(|(id, _)| id == l.id) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
            return Some(kept);
        }
        let _ = std::fs::remove_file(&tmp);
        age.is_some().then_some(kept)
    }

    /// A small text file from an address, or None.
    fn get(&self, url: &str) -> Option<String> {
        let out = self.curl().args(["--max-time", "20", url]).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn curl(&self) -> Command {
        let mut c = Command::new("curl");
        c.args(["-fsSL", "--retry", "2", "--connect-timeout", "15", "--max-filesize", MAX_BYTES, "-A", &self.agent]).stdin(Stdio::null()).stderr(Stdio::null());
        c
    }

    fn download(&self, url: &str, to: &Path) -> Result<(), String> {
        let status = self.curl().arg("--max-time").arg("120").arg("-o").arg(to).arg(url).stdout(Stdio::null()).status().map_err(no_curl)?;
        if status.success() { Ok(()) } else { Err(t!("download-failed").into()) }
    }

    /// Install a plugin from the list: the archive of the release chosen for it is downloaded
    /// and must match the checksum pinned in the list, and hold the version the list names.
    /// The folder it's installed in (off until it's turned on).
    pub fn install(&self, l: &Listing, check: Check) -> Result<PathBuf, String> {
        if l.download.is_empty() {
            return Err(match &self.for_whom {
                Some(app) => t!("no-release", name = l.name.as_str(), app = app.as_str()),
                None => t!("no-release-apps", name = l.name.as_str()),
            });
        }
        let stage = Staging::new(&self.dir)?;
        let file = stage.0.join("download.tar.gz");
        self.download(&l.download, &file)?;
        if sha256(&file)? != l.sha256 {
            return Err(t!("not-matching").into());
        }
        self.place(&stage, &file, Some((&l.id, &l.version)), check)
    }

    /// Install from an archive on this computer, a plugin's folder, or an address: for a plugin
    /// that isn't in the list (nothing is checked against a checksum, since there is none).
    pub fn install_from(&self, source: &str, check: Check) -> Result<PathBuf, String> {
        let stage = Staging::new(&self.dir)?;
        if source.starts_with("https://") || source.starts_with("http://") {
            let file = stage.0.join("download.tar.gz");
            self.download(source, &file)?;
            return self.place(&stage, &file, None, check);
        }
        let path = PathBuf::from(source);
        if path.is_dir() {
            // A folder: copied as it is, under its own name.
            let id = path.canonicalize().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase())).unwrap_or_default();
            let to = stage.0.join("unpacked").join(&id);
            copy_dir(&path, &to)?;
            return self.finish(&stage, &to, &id, None, check);
        }
        if !path.is_file() {
            return Err(t!("not-a-source", source = source));
        }
        self.place(&stage, &path, None, check)
    }

    /// Unpack an archive in the staging folder and install the plugin in it. `listed` is the
    /// listing's id and version; without one the id is the name of the folder in the archive,
    /// or of the archive.
    fn place(&self, stage: &Staging, archive: &Path, listed: Option<(&str, &str)>, check: Check) -> Result<PathBuf, String> {
        let bad = || t!("not-a-plugin").to_string();
        // Its names are read first: nothing is unpacked from an archive that reaches outside.
        let names = Command::new("tar").arg("-tzf").arg(archive).stdin(Stdio::null()).stderr(Stdio::null()).output().map_err(|e| t!("cant-run", program = "tar", error = e.to_string()))?;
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
        let (root, name) = if into.join(crate::places::CONF).is_file() {
            let stem = archive.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            (into.clone(), stem.split('.').next().unwrap_or("").to_string())
        } else {
            let inner = std::fs::read_dir(&into).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).find(|p| p.join(crate::places::CONF).is_file()).ok_or_else(bad)?;
            let name = inner.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            (inner, name)
        };
        match listed {
            Some((id, version)) => self.finish(stage, &root, id, Some(version), check),
            None => self.finish(stage, &root, &name, None, check),
        }
    }

    /// Check the unpacked plugin and move it into the plugins folder as `id`, in place of the
    /// one that's there. `version`, from the list, is the one its plugin.conf must name.
    fn finish(&self, stage: &Staging, root: &Path, id: &str, version: Option<&str>, check: Check) -> Result<PathBuf, String> {
        if !valid_id(id) {
            return Err(t!("bad-id", id = id));
        }
        check_tree(root)?;
        let text = std::fs::read_to_string(root.join(crate::places::CONF)).map_err(|_| t!("no-conf").to_string())?;
        // The id a plugin gives itself is the one it keeps: a listing's must be it, and one
        // installed from an archive or a folder goes in under it, whatever the archive's called.
        let declared = Manifest::parse(id, root, &text).declared_id;
        let id = match (declared.as_str(), version) {
            ("", _) => id,
            (d, Some(_)) if d != id => return Err(t!("not-matching").into()),
            (d, None) if !valid_id(d) => return Err(t!("bad-id", id = d)),
            (d, _) => d,
        };
        let has = check(id, root, &text)?;
        if version.is_some_and(|v| v != has) {
            return Err(t!("not-matching").into());
        }
        let to = self.dir.join(id);
        swap(root, &to, &stage.0.join("before"))?;
        Ok(to)
    }

    /// Take a plugin out of the folder. Its settings stay in the settings file, so installing
    /// it again finds them.
    pub fn remove(&self, id: &str) -> Result<(), String> {
        if !valid_id(id) {
            return Err(t!("not-here", id = id));
        }
        let dir = self.dir.join(id);
        let meta = dir.symlink_metadata().map_err(|_| t!("not-here", id = id))?;
        // A link (a plugin being written somewhere else): only the link goes.
        let done = if meta.is_dir() { std::fs::remove_dir_all(&dir) } else { std::fs::remove_file(&dir) };
        done.map_err(|e| t!("cant-remove", path = dir.display().to_string(), error = e.to_string()))
    }
}

/// The check for the apps' plugins: a plugin.conf that adds something to at least one app, for
/// a plugin API this crate speaks.
pub fn check_app_plugin(id: &str, root: &Path, text: &str) -> Result<String, String> {
    let m = Manifest::parse(id, root, text);
    let first = m
        .commands
        .iter()
        .map(|c| &c.apps)
        .chain(m.panels.iter().map(|c| &c.apps))
        .chain(m.templates.iter().map(|c| &c.apps))
        .chain(m.formatters.iter().map(|c| &c.apps))
        .chain(m.actions.iter().map(|c| &c.apps))
        .chain(m.statuses.iter().map(|c| &c.apps))
        .chain(m.completers.iter().map(|c| &c.apps))
        .chain(m.hovers.iter().map(|c| &c.apps))
        .chain(m.codeblocks.iter().map(|c| &c.apps))
        .chain(m.link_providers.iter().map(|c| &c.apps))
        .chain(m.tag_providers.iter().map(|c| &c.apps))
        .flatten()
        .next();
    let Some(first) = first else { return Err(t!("adds-nothing").into()) };
    if m.api > crate::API {
        return Err(t!("needs-newer", name = m.name.as_str(), app = app_name(first)));
    }
    Ok(m.version)
}

/// An app's name from its id, for a person: `notes` is Rivet Notes.
pub fn app_name(id: &str) -> String {
    match id {
        "ftp" => "Rivet FTP".into(),
        "longshot" => "Rivet Long Shot".into(),
        "shell" => "Rivet Shell".into(),
        "softcore" => "Softcore".into(),
        "tui" | "rivetctl" => "Rivet Manager TUI".into(),
        _ => {
            let mut c = id.chars();
            match c.next() {
                Some(f) => format!("Rivet {}{}", f.to_uppercase(), c.as_str()),
                None => String::new(),
            }
        }
    }
}

/// Sample listings, for screenshots of Get Plugins.
pub fn sample() -> Vec<Listing> {
    let l = |id: &str, name: &str, description: &str, author: &str, apps: &[&str], version: &str, permissions: &[Permission]| Listing {
        id: id.into(),
        name: name.into(),
        description: description.into(),
        author: author.into(),
        apps: apps.iter().map(|a| a.to_string()).collect(),
        version: version.into(),
        permissions: permissions.to_vec(),
        official: author == "Rivetsoft",
        ..Default::default()
    };
    vec![
        l("case", "Change Case", "Turns the selected text uppercase, lowercase or Title Case", "Rivetsoft", &["notes", "edit"], "1.0", &[Permission::Read, Permission::Write]),
        l("image-shrink", "Image Shrink", "Makes the chosen pictures smaller, as copies beside them", "Dana Ortiz", &["files"], "0.4.1", &[]),
        l("link-check", "Link Check", "Finds the links in the open file that no longer answer", "Dana Ortiz", &["notes", "edit"], "1.2.0", &[Permission::Read, Permission::Network]),
        l("sort-lines", "Sort Lines", "Sorts the selected lines, and takes out the ones that repeat", "Sam Rivera", &["edit"], "2.1.0", &[Permission::Read, Permission::Write]),
        l("word-goal", "Word Goal", "A daily word count goal in Peek, and how close today's notes are to it", "Sam Rivera", &["notes"], "0.3", &[Permission::Read]),
        l("zip-here", "Zip Here", "Makes a .zip of the chosen files beside them", "Sam Rivera", &["files"], "1.0.2", &[]),
    ]
}

fn no_curl(e: std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::NotFound { t!("install-curl").into() } else { t!("cant-run", program = "curl", error = e.to_string()) }
}

/// Move the plugin at `new` in as `to`, with the one that's there set aside as `aside` first.
/// When the new one can't go in, the old one goes back, rather than away with the staging folder.
fn swap(new: &Path, to: &Path, aside: &Path) -> Result<(), String> {
    let had = to.symlink_metadata().is_ok();
    if had {
        std::fs::rename(to, aside).map_err(|e| t!("cant-replace", path = to.display().to_string(), error = e.to_string()))?;
    }
    std::fs::rename(new, to).map_err(|e| {
        if had {
            let _ = std::fs::rename(aside, to);
        }
        t!("cant-place", path = to.display().to_string(), error = e.to_string())
    })
}

/// How long a staging folder is left alone: no install takes this long, and another program
/// (an app, Rivet Manager) may be partway through one.
const LEFT_AFTER: Duration = Duration::from_secs(60 * 60);

/// Take away the staging folders of installs that were stopped partway (the program was ended,
/// the power went): the ones nothing has been put in for `after`.
fn clear_left(dir: &Path, after: Duration) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d >= after);
        if old && e.file_name().to_string_lossy().starts_with(STAGING) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// What a staging folder's name starts with, before the number of the process it belongs to.
const STAGING: &str = ".installing-";

/// A folder to work in, inside the plugins folder so the finished plugin moves into place in
/// one step. Its name starts with a dot and the unpacked files go a level down, so a plugin
/// half unpacked is never taken for one that's installed.
struct Staging(PathBuf);

impl Staging {
    fn new(dir: &Path) -> Result<Staging, String> {
        clear_left(dir, LEFT_AFTER);
        let stage = dir.join(format!("{STAGING}{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&stage);
        std::fs::create_dir_all(stage.join("unpacked")).map_err(|e| t!("cant-make", path = stage.display().to_string(), error = e.to_string()))?;
        Ok(Staging(stage))
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn sha256(file: &Path) -> Result<String, String> {
    let out = Command::new("sha256sum").arg(file).stdin(Stdio::null()).output().map_err(|e| t!("cant-run", program = "sha256sum", error = e.to_string()))?;
    Ok(String::from_utf8_lossy(&out.stdout).split_whitespace().next().unwrap_or("").to_lowercase())
}

/// A path inside an archive that stays inside the folder it's unpacked in.
pub fn stays_inside(p: &Path) -> bool {
    p.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

/// Nothing in a plugin's folder may point outside it: links are followed when it runs.
pub fn check_tree(dir: &Path) -> Result<(), String> {
    for e in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let (path, kind) = (e.path(), e.file_type().map_err(|e| e.to_string())?);
        if kind.is_symlink() {
            let target = std::fs::read_link(&path).map_err(|e| e.to_string())?;
            if !target.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir)) {
                return Err(t!("link-outside").into());
            }
        } else if kind.is_dir() {
            check_tree(&path)?;
        } else if !kind.is_file() {
            return Err(t!("not-a-file").into());
        }
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(from).map_err(|e| t!("cant-read", path = from.display().to_string(), error = e.to_string()))?.flatten() {
        let (src, dst, kind) = (e.path(), to.join(e.file_name()), e.file_type().map_err(|e| e.to_string())?);
        if kind.is_dir() {
            copy_dir(&src, &dst)?;
        } else if kind.is_symlink() {
            let target = std::fs::read_link(&src).map_err(|e| e.to_string())?;
            std::os::unix::fs::symlink(target, &dst).map_err(|e| e.to_string())?;
        } else {
            // `copy` keeps the file's permissions, so a script stays runnable.
            std::fs::copy(&src, &dst).map_err(|e| t!("cant-copy", path = src.display().to_string(), error = e.to_string()))?;
        }
    }
    Ok(())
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
        let list = parse(&text, false, "").unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].id.as_str(), list[0].homepage.as_str(), list[0].releases.len()), ("weather", "", 1));
        // A list on this computer may point at files here.
        assert_eq!(parse(&text, true, "").unwrap().len(), 2);
        assert!(parse("<html>", false, "").is_err());
        assert!(valid_id("disk-space_2") && !valid_id("Disk") && !valid_id(".hidden") && !valid_id("a/b") && !valid_id("") && !valid_id("-x"));
    }

    #[test]
    fn official_listings_the_apps_they_add_to_and_the_app_they_need() {
        let home = "https://github.com/rivetsoft/plugins/tree/main/apps/plugins/";
        let text = format!(
            r#"{{"plugins":[
            {{"id":"case","name":"Change Case","homepage":"{home}case","license":"MIT","apps":["notes","edit","Not An App"],"requires":{{"program":"rivet-ftp","name":"Rivet FTP"}},"releases":[{{"version":"1.1","download":"https://x.org/f.tar.gz","sha256":"{a}","min_versions":{{"notes":"0.8.0"}}}}]}},
            {{"id":"other","name":"Not Ours","homepage":"{home}case","releases":[{{"version":"1","download":"https://x.org/n.tar.gz","sha256":"{a}"}}]}},
            {{"id":"odd","name":"Odd","requires":{{"program":"/bin/sh"}},"releases":[{{"version":"1","download":"https://x.org/o.tar.gz","sha256":"{a}"}}]}}
            ]}}"#,
            a = sum('a')
        );
        let list = parse(&text, false, home).unwrap();
        let case = list.iter().find(|l| l.id == "case").unwrap();
        assert!(case.official);
        assert_eq!((case.apps.clone(), case.license.as_str()), (vec!["notes".to_string(), "edit".to_string()], "MIT"));
        assert_eq!(case.requires.as_ref().map(|r| (r.program.as_str(), r.name.as_str())), Some(("rivet-ftp", "Rivet FTP")));
        assert_eq!(case.releases[0].min_for("notes"), "0.8.0");
        assert_eq!(case.releases[0].min_for("edit"), "");
        // Only its own folder makes a listing official.
        assert!(!list.iter().find(|l| l.id == "other").unwrap().official);
        assert!(list.iter().find(|l| l.id == "odd").unwrap().requires.is_none());
    }

    #[test]
    fn releases_that_cant_be_used_are_skipped() {
        let text = format!(
            r#"{{"plugins":[{{"id":"w","name":"W","releases":[
            {{"version":"1.4","download":"https://x.org/w.zip","sha256":"{a}"}},
            {{"version":"1.3","download":"https://x.org/w-1.3.tar.gz","sha256":"abc"}},
            {{"version":"1.2","download":"https://x.org/w-1.2.tar.gz","sha256":"{a}","min_version":"soon"}},
            {{"version":"1.15","download":"https://x.org/w-1.15.tar.gz","sha256":"{a}","min_versions":{{"notes":"later"}}}},
            {{"version":"","download":"https://x.org/w.tar.gz","sha256":"{a}"}},
            {{"version":"1.1","download":"https://x.org/w-1.1.tar.gz","sha256":"{big}","min_version":"0.6"}},
            {{"version":"1.1","download":"https://x.org/again.tar.gz","sha256":"{a}"}},
            {{"version":"1.0","download":"https://x.org/w-1.0.tar.gz","sha256":"{a}"}}
            ]}}]}}"#,
            a = sum('a'),
            big = sum('B')
        );
        let list = parse(&text, false, "").unwrap();
        let versions: Vec<&str> = list[0].releases.iter().map(|r| r.version.as_str()).collect();
        assert_eq!(versions, ["1.1", "1.0"]);
        assert_eq!((list[0].releases[0].sha256.as_str(), list[0].releases[0].min_version.as_str()), (sum('b').as_str(), "0.6"));
    }

    #[test]
    fn what_a_marketplace_shows_and_the_versions_a_release_runs_on() {
        let text = format!(
            r#"{{"plugins":[{{"id":"case","name":"Change Case","publisher":"rivetsoft","repository":"https://github.com/rivetsoft/plugins","icon":"http://x.org/i.svg",
            "screenshots":[{{"url":"https://x.org/a.png","caption":"In Notes"}},{{"url":"file:///a.png"}}],"categories":["writing","Games"],"tags":["Text"],"permissions":["read","write","teleport"],
            "releases":[
            {{"version":"3.0.0","download":"https://x.org/c-3.tar.gz","sha256":"{a}","api":{next},"signature":"https://x.org/c-3.tar.gz.sig"}},
            {{"version":"2.0.0","download":"https://x.org/c-2.tar.gz","sha256":"{a}","min_versions":{{"notes":"0.9.0"}}}},
            {{"version":"1.0.0","download":"https://x.org/c-1.tar.gz","sha256":"{a}","below_versions":{{"notes":"0.9.0"}}}},
            {{"version":"0.9.0","download":"https://x.org/c-0.tar.gz","sha256":"{a}","below_versions":{{"notes":"later"}}}}
            ]}}]}}"#,
            a = sum('a'),
            next = crate::API + 1
        );
        let list = parse(&text, false, "").unwrap();
        let l = &list[0];
        assert_eq!((l.publisher.as_str(), l.repository.as_str(), l.icon.as_str()), ("rivetsoft", "https://github.com/rivetsoft/plugins", ""));
        assert_eq!(l.screenshots, [("https://x.org/a.png".to_string(), "In Notes".to_string())]);
        assert_eq!((l.categories.clone(), l.tags.clone(), l.permissions.clone()), (vec!["writing".to_string()], vec!["text".to_string()], vec![Permission::Read, Permission::Write]));
        assert_eq!(l.releases.len(), 3);
        assert_eq!((l.releases[0].api, l.releases[0].signature.as_str(), l.releases[1].api), (crate::API + 1, "https://x.org/c-3.tar.gz.sig", 1));
        // A release for a newer plugin API is passed over, as one for a newer app is, and one
        // that stops below a version isn't chosen from it on.
        let v = |notes: &str| choose(l, &[("notes", notes)], &[]).map(|r| r.version.clone());
        assert_eq!(v("0.9.0").as_deref(), Some("2.0.0"));
        assert_eq!(v("0.8.5").as_deref(), Some("1.0.0"));
        let only_one = Listing { releases: vec![l.releases[2].clone()], ..l.clone() };
        assert!(choose(&only_one, &[("notes", "0.9.0")], &[]).is_none());
    }

    #[test]
    fn the_index_gives_each_list_its_own_listings() {
        let text = format!(
            r#"{{"format":1,"plugins":[
            {{"id":"notes","list":"shell","apps":["shell"],"name":"Notes","official":true,"releases":[{{"version":"1.2","download":"https://x.org/n.tar.gz","sha256":"{a}","api":1,"min_versions":{{"shell":"0.7.0"}}}}]}},
            {{"id":"notes","list":"apps","apps":["notes"],"name":"Notes Extras","releases":[{{"version":"0.1","download":"https://x.org/e.tar.gz","sha256":"{a}","api":1}}]}},
            {{"id":"case","list":"apps","apps":["notes","edit"],"name":"Change Case","permissions":["read","write","launch"],"releases":[{{"version":"1.0","download":"https://x.org/c.tar.gz","sha256":"{a}","api":1}}]}}
            ],"revoked":[]}}"#,
            a = sum('a')
        );
        let names = |list: &str| parse_list(&text, false, "", list).unwrap().iter().map(|l| l.name.clone()).collect::<Vec<_>>();
        assert_eq!(names("apps"), ["Change Case", "Notes Extras"]);
        assert_eq!(names("shell"), ["Notes"]);
        // Rivet Shell's one version is its app's in the index, and is held to as before.
        let shell = parse_list(&text, false, "", "shell").unwrap();
        assert!(choose(&shell[0], &[("shell", "0.7.0")], &[]).is_some() && choose(&shell[0], &[("shell", "0.6.0")], &[]).is_none());
        // The shell's permissions are the shell's to read.
        let apps = parse_list(&text, false, "", "apps").unwrap();
        assert_eq!(apps[0].permissions, [Permission::Read, Permission::Write]);
        // A list's own file names no list, and reads the same either way.
        let own = text.replace(r#""list":"shell","#, "").replace(r#""list":"apps","#, "");
        assert_eq!(parse_list(&own, false, "", "apps").unwrap().len(), parse(&own, false, "").unwrap().len());
        assert_eq!(app_name("softcore"), "Softcore");
    }

    #[test]
    fn covers_are_read_from_the_listing_and_checked_by_their_header() {
        let text = |cover: &str| format!(r#"{{"plugins":[{{"id":"case","name":"Change Case","cover":"{cover}","releases":[{{"version":"1.0","download":"https://x.org/c.tar.gz","sha256":"{}"}}]}}]}}"#, sum('a'));
        let cover = |c: &str, local: bool| parse(&text(c), local, "").unwrap()[0].cover.clone();
        assert_eq!(cover("https://x.org/case.png", false), "https://x.org/case.png");
        assert_eq!(cover("https://x.org/case.WEBP", false), "https://x.org/case.WEBP");
        // Not https, not a PNG or WebP by its name, or a file outside a list on this computer: none.
        for bad in ["http://x.org/case.png", "https://x.org/case.gif", "file:///tmp/case.png"] {
            assert_eq!(cover(bad, false), "", "{bad}");
        }
        assert_eq!(cover("file:///tmp/case.png", true), "file:///tmp/case.png");
        let png = |w: u32, h: u32, len: usize| {
            let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
            b.extend(w.to_be_bytes());
            b.extend(h.to_be_bytes());
            b.resize(len, 0);
            b
        };
        assert!(cover_ok(&png(1280, 720, 64)));
        assert!(!cover_ok(&png(1920, 1080, 64)));
        assert!(!cover_ok(&png(1280, 720, COVER_MAX_BYTES + 1)));
        let mut webp = b"RIFF\0\0\0\0WEBPVP8X".to_vec();
        webp.resize(24, 0);
        webp.extend([0xff, 0x04, 0x00, 0xcf, 0x02, 0x00]);
        assert!(cover_ok(&webp));
        assert!(!cover_ok(b"GIF89a, which is no cover at all, padded out"));
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert!(at_most("0.6.0", "0.6.0") && at_most("0.6", "0.6.0") && at_most("0.6.0", "0.6"));
        assert!(at_most("0.6.9", "0.7.0") && at_most("0.9", "0.10") && at_most("0.7.0", "0.7.0-alpha.1"));
        assert!(!at_most("0.7.0", "0.6.0") && !at_most("1", "0.99.99") && !at_most("0.10", "0.9"));
        assert!(!at_most("x", "1.0") && !at_most("1..0", "2.0"));
    }

    fn listing() -> Listing {
        let r = |v: &str, min: &str, notes: &str| Release { version: v.into(), download: format!("https://x.org/w-{v}.tar.gz"), sha256: sum('a'), min_version: min.into(), min_versions: if notes.is_empty() { Vec::new() } else { vec![("notes".into(), notes.into())] }, ..Default::default() };
        Listing { id: "weather".into(), name: "Weather".into(), releases: vec![r("1.2", "0.8.0", "0.9.0"), r("1.1", "0.7", ""), r("1.0", "", "")], ..Default::default() }
    }

    #[test]
    fn the_newest_release_the_apps_run_is_chosen() {
        let l = listing();
        let v = |have: &[(&str, &str)]| choose(&l, have, &[]).map(|r| r.version.clone());
        assert_eq!(v(&[("shell", "0.8.1")]).as_deref(), Some("1.2"));
        assert_eq!(v(&[("shell", "0.7.0")]).as_deref(), Some("1.1"));
        assert_eq!(v(&[("shell", "0.6.0")]).as_deref(), Some("1.0"));
        // An app with a minimum of its own is held to it, not to the list's general one.
        assert_eq!(v(&[("notes", "0.8.5")]).as_deref(), Some("1.1"));
        assert_eq!(v(&[("notes", "0.9.0"), ("edit", "0.8.0")]).as_deref(), Some("1.2"));
        assert_eq!(v(&[("notes", "0.9.0"), ("edit", "0.7.9")]).as_deref(), Some("1.1"));
        // No app at all: the newest.
        assert_eq!(v(&[]).as_deref(), Some("1.2"));
        let only_new = Listing { releases: l.releases[..1].to_vec(), ..l.clone() };
        assert!(choose(&only_new, &[("shell", "0.7.9")], &[]).is_none());
        let list = chosen(vec![l.clone(), only_new], &[("shell", "0.7.0")], &[]);
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].version.as_str(), list[0].download.as_str()), ("1.1", "https://x.org/w-1.1.tar.gz"));
        assert!(update("weather", "1.0", &list).is_some() && update("weather", "1.1", &list).is_none() && update("clock", "1.0", &list).is_none());
    }

    #[test]
    fn revoked_releases_are_never_chosen() {
        let l = listing();
        let one = Revocation { id: "weather".into(), versions: vec!["1.2".into()], reason: "It sent your location away.".into() };
        assert_eq!(choose(&l, &[("shell", "0.9")], std::slice::from_ref(&one)).map(|r| r.version.as_str()), Some("1.1"));
        let all = Revocation { versions: Vec::new(), ..one.clone() };
        assert!(choose(&l, &[("shell", "0.9")], std::slice::from_ref(&all)).is_none());
        let other = Revocation { id: "clock".into(), ..all };
        assert_eq!(choose(&l, &[("shell", "0.9")], &[other]).map(|r| r.version.as_str()), Some("1.2"));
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
        // Only a plugin installed from the list is turned off; one that came another way never is.
        let store = Store { dir: PathBuf::from("/home/u/.local/share/rivet-plugins"), ..Store::apps() };
        let mine = store.dir.join("weather");
        assert_eq!(store.revoked_why("weather", "1.0", &mine, &list), Some("It sent your location to an address it didn't name."));
        assert_eq!(store.revoked_why("weather", "1.1", &mine, &list), None);
        assert_eq!(store.revoked_why("weather", "1.0", Path::new("/usr/share/rivet-plugins/weather"), &list), None);
        assert_eq!(store.revoked_why("weather", "1.0", &store.dir.join("included/weather"), &list), None);
    }

    #[test]
    fn archives_stay_in_their_folder() {
        assert!(stays_inside(Path::new("weather/plugin.conf")) && stays_inside(Path::new("./plugin.conf")));
        assert!(!stays_inside(Path::new("../x")) && !stays_inside(Path::new("/etc/x")) && !stays_inside(Path::new("a/../../x")));
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rivet-ext-store-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// An update that can't be put in place leaves the plugin that was there, where it was.
    #[test]
    fn an_update_that_cant_go_in_leaves_the_old_plugin() {
        let root = scratch("swap");
        let (to, aside) = (root.join("case"), root.join("before"));
        std::fs::create_dir_all(&to).unwrap();
        std::fs::write(to.join("plugin.conf"), "version=1.0\n").unwrap();
        // Nothing to move in: the second step fails after the first is done.
        assert!(swap(&root.join("gone"), &to, &aside).is_err());
        assert_eq!(std::fs::read_to_string(to.join("plugin.conf")).unwrap(), "version=1.0\n");
        assert!(!aside.exists());
        // One that's there goes in, with the old one set aside.
        let new = root.join("new");
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(new.join("plugin.conf"), "version=1.1\n").unwrap();
        swap(&new, &to, &aside).unwrap();
        assert_eq!(std::fs::read_to_string(to.join("plugin.conf")).unwrap(), "version=1.1\n");
        assert!(aside.join("plugin.conf").is_file() && !new.exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The staging folder of an install that was stopped partway goes at the next install, once
    /// it's old enough to be nobody's; a plugin and a newer staging folder are left alone.
    #[test]
    fn staging_folders_left_behind_are_cleared() {
        let root = scratch("left");
        let (left, plugin) = (root.join(format!("{STAGING}1")), root.join("case"));
        std::fs::create_dir_all(left.join("unpacked")).unwrap();
        std::fs::create_dir_all(&plugin).unwrap();
        clear_left(&root, LEFT_AFTER);
        assert!(left.is_dir() && plugin.is_dir(), "another program may be using it");
        clear_left(&root, Duration::ZERO);
        assert!(!left.exists() && plugin.is_dir());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn links_out_of_a_plugin_are_refused() {
        let dir = scratch("links");
        std::fs::create_dir_all(dir.join("lib")).unwrap();
        std::fs::write(dir.join("plugin.conf"), "program=./a.sh\n").unwrap();
        std::os::unix::fs::symlink("lib", dir.join("inside")).unwrap();
        assert!(check_tree(&dir).is_ok());
        std::os::unix::fs::symlink("/etc/passwd", dir.join("lib/out")).unwrap();
        assert!(check_tree(&dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_apps_check() {
        let d = Path::new("/x");
        assert_eq!(check_app_plugin("case", d, "name=Case\nversion=1.0\nprogram=case.py\ncommand.upper=notes,edit|Upper\n"), Ok("1.0".into()));
        assert!(check_app_plugin("disk", d, "name=Disk\nversion=1\nexec=./disk.sh\n").is_err());
        assert!(check_app_plugin("new", d, "name=New\napi=99\ncommand.x=notes|X\nprogram=x\n").is_err());
    }

    /// A list on this computer, its archive and its checksum, installed, updated and removed,
    /// the way Manager and rivet-tui do it, with nothing from the network.
    #[test]
    fn install_update_and_remove_from_a_list_here() {
        if Command::new("curl").arg("--version").output().is_err() || Command::new("sha256sum").arg("--version").output().is_err() {
            return;
        }
        let root = scratch("install");
        let pack = |version: &str| {
            let src = root.join(format!("src-{version}/case"));
            std::fs::create_dir_all(&src).unwrap();
            std::fs::write(src.join("plugin.conf"), format!("name=Change Case\nversion={version}\nprogram=case.py\npermissions=read,write\ncommand.upper=notes,edit|Make Uppercase\n")).unwrap();
            std::fs::write(src.join("case.py"), "print()\n").unwrap();
            let archive = root.join(format!("case-{version}.tar.gz"));
            assert!(Command::new("tar").arg("-czf").arg(&archive).arg("-C").arg(src.parent().unwrap()).arg("case").status().unwrap().success());
            (format!("file://{}", archive.display()), sha256(&archive).unwrap())
        };
        let (d1, s1) = pack("1.0");
        let list = root.join("registry.json");
        let write = |rels: &[(&str, &str, &str)]| {
            let rels: Vec<serde_json::Value> = rels.iter().map(|(v, d, s)| serde_json::json!({"version": v, "download": d, "sha256": s})).collect();
            std::fs::write(&list, serde_json::json!({"plugins": [{"id": "case", "name": "Change Case", "apps": ["notes", "edit"], "releases": rels}]}).to_string()).unwrap();
        };
        write(&[("1.0", &d1, &s1)]);
        let store = Store { list: list.display().to_string(), env: "RIVET_EXT_TEST_NO_SUCH_LIST", dir: root.join("installed"), kept: root.join("state/revoked.json"), ..Store::apps() };
        std::fs::create_dir_all(&store.dir).unwrap();
        let got = store.fetch(&[("notes", "1.0")]).unwrap();
        assert_eq!(got.len(), 1);
        let dir = store.install(&got[0], &check_app_plugin).unwrap();
        assert_eq!(dir, store.dir.join("case"));
        assert!(dir.join("case.py").is_file());
        // A checksum that doesn't match installs nothing, and leaves what's there.
        let wrong = Listing { sha256: sum('0'), version: "1.1".into(), ..got[0].clone() };
        assert_eq!(store.install(&wrong, &check_app_plugin), Err(t!("not-matching").to_string()));
        assert!(dir.join("case.py").is_file());
        // A newer release replaces it.
        let (d2, s2) = pack("1.1");
        write(&[("1.1", &d2, &s2), ("1.0", &d1, &s1)]);
        let got = store.fetch(&[("notes", "1.0")]).unwrap();
        let l = update("case", "1.0", &got).unwrap();
        store.install(l, &check_app_plugin).unwrap();
        assert!(std::fs::read_to_string(dir.join("plugin.conf")).unwrap().contains("version=1.1"));
        assert!(!std::fs::read_dir(&store.dir).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with('.')));
        // A plugin.conf naming another version than the list's isn't installed.
        let liar = Listing { version: "2.0".into(), ..l.clone() };
        assert!(store.install(&liar, &check_app_plugin).is_err());
        // From a folder, as an author tries one.
        store.remove("case").unwrap();
        assert!(!dir.exists());
        let from = store.install_from(&root.join("src-1.0/case").display().to_string(), &check_app_plugin).unwrap();
        assert!(from.join("plugin.conf").is_file());
        // A plugin that gives itself an id goes in under it, whatever its folder is called, and a
        // listing under another id doesn't install it.
        let renamed = root.join("src-1.0/case-copy");
        copy_dir(&root.join("src-1.0/case"), &renamed).unwrap();
        let conf = std::fs::read_to_string(renamed.join("plugin.conf")).unwrap();
        std::fs::write(
            renamed.join("plugin.conf"),
            format!(
                "id=case
{conf}"
            ),
        )
        .unwrap();
        assert_eq!(store.install_from(&renamed.display().to_string(), &check_app_plugin).unwrap(), store.dir.join("case"));
        assert!(!store.dir.join("case-copy").exists());
        std::fs::write(
            renamed.join("plugin.conf"),
            format!(
                "id=other
{conf}"
            ),
        )
        .unwrap();
        let archive = root.join("other.tar.gz");
        assert!(Command::new("tar").arg("-czf").arg(&archive).arg("-C").arg(root.join("src-1.0")).arg("case-copy").status().unwrap().success());
        let listed = Listing { id: "case".into(), version: "1.0".into(), download: format!("file://{}", archive.display()), sha256: sha256(&archive).unwrap(), ..Default::default() };
        assert_eq!(store.install(&listed, &check_app_plugin), Err(t!("not-matching").to_string()));
        assert!(store.remove("nothing").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
