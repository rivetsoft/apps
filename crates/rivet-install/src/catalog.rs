//! What can be installed: the Rivet apps in the catalog, plus any new one that shows up in the
//! releases (a tag `NAME-vX.Y.Z` with an archive for this computer), so a new app is installable
//! here the day it's released, even before the catalog names it.
//!
//! The catalog is fetched (`feed`) and kept in the cache folder, so a new app, a new blurb or icon,
//! or a hold lifted reaches people without a release of Rivet Manager or rivetctl. This program
//! carries a copy of its own, `catalog.json` beside this crate (`rivet catalog` writes it from the
//! apps' metadata), for the first run and for whenever the fetched one can't be used. A fetched
//! catalog only describes apps: what's downloaded still comes from the releases, checked against
//! their sums, and it can't change the names of an app this program knows (`vet`). docs/catalog.md
//! has the format.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock, RwLock};

use rivet_i18n::t;
use serde_json::Value;

use crate::channel::Channel;
use crate::releases::{Asset, Release, Version};

/// What sort of thing it is (changes what "Open" does and how it's described).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A window you open.
    App,
    /// Part of the desktop, started by the compositor (Rivet Shell): "Open" opens its settings.
    Shell,
    /// This program.
    Manager,
    /// A program for the terminal, with no window (rivetfetch): nothing to open.
    Command,
    /// A Wayland compositor (Softcore): chosen on the login screen, so installing it also lists
    /// it there, which asks for a password once.
    Compositor,
}

impl Kind {
    /// Its word in the catalog.
    pub fn word(self) -> &'static str {
        match self {
            Kind::App => "app",
            Kind::Shell => "shell",
            Kind::Manager => "manager",
            Kind::Command => "command",
            Kind::Compositor => "compositor",
        }
    }

    pub fn parse(w: &str) -> Option<Kind> {
        [Kind::App, Kind::Shell, Kind::Manager, Kind::Command, Kind::Compositor].into_iter().find(|k| k.word() == w)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// A short name (files, notes…), also the tag stem for apps found in the releases.
    pub id: String,
    pub title: String,
    /// The program, in ~/.local/bin.
    pub bin: String,
    /// Archive names start with this (rivet-notes-0.2.0-x86_64-linux.tar.gz), and the desktop
    /// file and icon are named after it.
    pub dist: String,
    /// Release tags are this plus the version.
    pub tag_prefix: String,
    pub blurb: String,
    pub kind: Kind,
    /// Listed under Utilities, apart from the apps (`category` in the catalog).
    pub utility: bool,
    /// What "Open" runs the program with.
    pub open_args: Vec<String>,
    /// Its icon, Retro (`data/PROGRAM.svg`), for an app the catalog names.
    pub icon: Option<Arc<str>>,
    /// Its Modern icon (`data/PROGRAM-modern.svg`).
    pub icon_modern: Option<Arc<str>>,
    /// Held back from release (`held` in its metadata): known here, never offered.
    pub held: bool,
    /// Held, but its nightly edge builds go out (`edge-while-held`): offered to people on the Edge
    /// channel only.
    pub edge_while_held: bool,
    /// Installed for everyone, as root, by the install.sh in its download (`system`: Rivet Greeter,
    /// which greetd's own user runs, so a copy in someone's ~/.local/bin is no use to it): known
    /// here, never offered, and named with how to install it.
    pub system: bool,
    /// Its name before a rename (Rivet Manager was rivet-welcome): an install from then is found
    /// and updated, and its old releases aren't taken for another app.
    pub was: Option<String>,
    /// Its program's name before only the program was renamed (Rivet Files' was `rivet`): an
    /// install from then is found and updated, and the old program goes once the new one is in.
    pub bin_was: Option<String>,
    /// The systems it builds and runs on (`linux`, `freebsd`), and it isn't listed on another
    /// (Softcore: its session, DRM and input code are Linux's). Empty for any.
    pub os: Vec<String>,
    /// The oldest Rivet Manager or rivetctl (whichever this is) that can install it, when this
    /// one is older: it's listed, but not installed or updated until this program is.
    pub needs_client: Option<Version>,
    /// Versions pulled for a bug or security hole (`yanked`): never offered or installed.
    pub yanked: Vec<Version>,
    /// The version its downloads are signed from (`signed`): from there on, and for every edge
    /// build, one without a good signature isn't installed. None while its releases aren't signed.
    pub signed_from: Option<Version>,
}

impl Entry {
    /// Its icon for a style: Modern's when `modern` and it has one, else Retro's.
    pub fn icon_svg(&self, modern: bool) -> Option<&str> {
        if modern { self.icon_modern.as_deref().or(self.icon.as_deref()) } else { self.icon.as_deref() }
    }

    /// Its icon for a style, drawn `px` pixels square: Burrow Bubble's Retro icon is drawn for 64 px
    /// and up, and its Modern one below that.
    pub fn icon_svg_at(&self, modern: bool, px: u32) -> Option<&str> {
        self.icon_svg(modern || (px < 64 && self.dist == "burrow-bubble"))
    }

    /// Whether a name someone typed is this app's: its id, program, archive name or title, now
    /// or before a rename.
    pub fn named(&self, name: &str) -> bool {
        let n = name.trim().to_lowercase();
        let before = self.was.as_deref().is_some_and(|w| n == w || w.strip_prefix("rivet-") == Some(n.as_str()) || n == w.replace('-', " "));
        before || self.id == n || self.bin == n || self.dist == n || self.title.to_lowercase() == n
    }

    /// Whether it builds and runs on the system `os`.
    pub fn runs_on(&self, os: &str) -> bool {
        self.os.is_empty() || self.os.iter().any(|o| o == os)
    }

    /// A bare entry for an app found in the releases, or named by a catalog.
    fn bare(id: &str, title: String, tag_prefix: &str) -> Entry {
        Entry {
            id: id.into(),
            title,
            bin: id.into(),
            dist: id.into(),
            tag_prefix: tag_prefix.into(),
            blurb: t!("catalog-new-blurb").into(),
            kind: Kind::App,
            utility: false,
            open_args: Vec::new(),
            icon: None,
            icon_modern: None,
            held: false,
            edge_while_held: false,
            system: false,
            was: None,
            bin_was: None,
            os: Vec::new(),
            needs_client: None,
            yanked: Vec::new(),
            signed_from: None,
        }
    }
}

/// The catalog formats this program reads, from 1 up to this one. A catalog in a newer one is
/// left alone, and the last one that could be read is used (docs/catalog.md).
pub const SCHEMA: u64 = 1;

/// The copy this program carries.
const BUILTIN: &str = include_str!("../catalog.json");

/// The built-in copy's icons by file name (build.rs: each app's `data/` icons the copy names).
mod builtin_icons {
    include!(concat!(env!("OUT_DIR"), "/builtin_icons.rs"));
}

/// An icon file the catalog names, beside it: where it is and its sum.
#[derive(Clone, Debug, PartialEq)]
pub struct IconRef {
    pub url: String,
    pub sha256: String,
}

impl IconRef {
    /// The file's name: `rivet-notes-modern.svg`.
    pub fn file(&self) -> &str {
        self.url.rsplit('/').next().unwrap_or_default()
    }
}

/// A catalog, read.
#[derive(Clone, Debug)]
pub struct Catalog {
    pub schema: u64,
    /// When CI made it, and from which commit (the built-in copy has neither).
    pub generated: Option<String>,
    pub commit: Option<String>,
    /// The oldest version of this program that reads it, when this one is older: it isn't used.
    pub needs_client: Option<Version>,
    pub apps: Vec<Entry>,
    /// Each app's icons, Retro and Modern, by its id.
    pub icons: BTreeMap<String, [IconRef; 2]>,
}

/// Why a catalog can't be used.
#[derive(Clone, Debug, PartialEq)]
pub enum Unusable {
    /// It's in a format newer than this program reads.
    Newer(u64),
    /// It isn't a catalog, or an app in it is named in a way that could reach outside its own
    /// files.
    Bad(String),
}

impl std::fmt::Display for Unusable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unusable::Newer(n) => f.write_str(&t!("catalog-newer", format = n.to_string(), program = crate::host().title, reads = SCHEMA.to_string())),
            Unusable::Bad(why) => f.write_str(&t!("catalog-garbled", detail = why.as_str())),
        }
    }
}

/// A name that is safe as a file name and a tag: lowercase letters, digits and dashes.
fn safe_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && !s.starts_with('-') && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A tag prefix: `v` alone (Rivet Files) or a safe name and `-v`.
fn safe_prefix(s: &str) -> bool {
    s == "v" || s.strip_suffix("-v").is_some_and(safe_name)
}

/// This program's minimum in a `min_client` table, when this program is older than it.
fn needs(min_client: Option<&Value>, app: &str, version: &str) -> Option<Version> {
    let want = Version::parse(min_client?.get(app)?.as_str()?)?;
    let have = Version::parse(version).unwrap_or_default();
    (have < want).then_some(want)
}

/// Reads a catalog for the program `host` (its id, "manager" or "rivetctl", and its version).
/// `icon` gives an icon's text, from the cache or the built-in copy, when it's at hand.
pub fn parse(json: &str, host: (&str, &str), icon: &dyn Fn(&IconRef) -> Option<Arc<str>>) -> Result<Catalog, Unusable> {
    let v: Value = serde_json::from_str(json).map_err(|e| Unusable::Bad(e.to_string()))?;
    let schema = v.get("schema").and_then(Value::as_u64).ok_or_else(|| Unusable::Bad("no schema".into()))?;
    if schema > SCHEMA {
        return Err(Unusable::Newer(schema));
    }
    if schema == 0 {
        return Err(Unusable::Bad("schema 0".into()));
    }
    let list = v.get("apps").and_then(Value::as_array).ok_or_else(|| Unusable::Bad("no apps".into()))?;
    let text = |a: &Value, k: &str| a.get(k).and_then(Value::as_str).map(str::to_string);
    let flag = |a: &Value, k: &str| a.get(k).and_then(Value::as_bool).unwrap_or(false);
    let mut apps = Vec::new();
    let mut icons = BTreeMap::new();
    for a in list {
        let need = |k: &str| text(a, k).ok_or_else(|| Unusable::Bad(format!("an app has no {k}")));
        let (id, title, bin, dist, tag_prefix) = (need("id")?, need("title")?, need("bin")?, need("dist")?, need("tag_prefix")?);
        let (was, bin_was) = (text(a, "was"), text(a, "bin_was"));
        if ![&id, &bin, &dist].into_iter().chain(was.as_ref()).chain(bin_was.as_ref()).all(|n| safe_name(n)) || !safe_prefix(&tag_prefix) {
            return Err(Unusable::Bad(format!("{id}'s names")));
        }
        let mut needs_client = needs(a.get("min_client"), host.0, host.1);
        // A kind this program doesn't know needs a newer one, which the catalog says with
        // min_client; without it, the app is left out.
        let kind = match Kind::parse(&text(a, "kind").unwrap_or_else(|| "app".into())) {
            Some(k) => k,
            None if needs_client.is_some() => Kind::App,
            None if a.get("min_client").and_then(|m| m.get(host.0)).is_some() => {
                needs_client = Version::parse(host.1);
                Kind::App
            }
            None => continue,
        };
        let refs = a.get("icons").and_then(|i| {
            let one = |style: &str| {
                let r = i.get(style)?;
                Some(IconRef { url: text(r, "url")?, sha256: text(r, "sha256")?.to_ascii_lowercase() })
            };
            Some([one("retro")?, one("modern")?])
        });
        let mut e = Entry::bare(&id, title, &tag_prefix);
        e.bin = bin;
        e.dist = dist;
        e.blurb = text(a, "blurb").unwrap_or_default();
        e.kind = kind;
        e.utility = text(a, "category").as_deref() == Some("utility");
        e.open_args = if kind == Kind::Shell { vec!["settings".into()] } else { Vec::new() };
        e.icon = refs.as_ref().and_then(|r| icon(&r[0]));
        e.icon_modern = refs.as_ref().and_then(|r| icon(&r[1]));
        e.held = flag(a, "held");
        e.edge_while_held = flag(a, "edge_while_held");
        e.system = flag(a, "system");
        e.was = was;
        e.bin_was = bin_was;
        e.os = a.get("os").and_then(Value::as_array).map(|l| l.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default();
        e.needs_client = needs_client;
        e.yanked = a.get("yanked").and_then(Value::as_array).map(|l| l.iter().filter_map(Value::as_str).filter_map(Version::parse).collect()).unwrap_or_default();
        // A version that doesn't read still says its downloads are signed: from the first.
        e.signed_from = a.get("signed_from").map(|v| v.as_str().and_then(Version::parse).unwrap_or_default());
        if apps.iter().any(|o: &Entry| o.id == e.id) {
            return Err(Unusable::Bad(format!("{} twice", e.id)));
        }
        if let Some(r) = refs {
            icons.insert(e.id.clone(), r);
        }
        apps.push(e);
    }
    Ok(Catalog {
        schema,
        generated: text(&v, "generated"),
        commit: text(&v, "commit"),
        needs_client: needs(v.get("min_client"), host.0, host.1),
        apps,
        icons,
    })
}

/// A built-in icon by its file name.
pub(crate) fn builtin_icon(file: &str) -> Option<Arc<str>> {
    builtin_icons::ICONS.iter().find(|(n, _)| *n == file).map(|(_, svg)| Arc::from(*svg))
}

/// The program using the engine, as a catalog's min_client names it.
fn host_pair() -> (&'static str, &'static str) {
    let h = crate::host();
    (h.app, h.version)
}

/// The copy this program carries.
pub fn builtin() -> Arc<Catalog> {
    static B: OnceLock<Arc<Catalog>> = OnceLock::new();
    B.get_or_init(|| Arc::new(parse(BUILTIN, host_pair(), &|r| builtin_icon(r.file())).expect("the built-in catalog reads"))).clone()
}

/// A fetched catalog, made safe against the built-in one: an app this program knows keeps its
/// program, archive, tag and old names (so a catalog can never point it at another app's
/// downloads or take another program away), and a new app can't use a name that's already
/// another's or bring old names of its own. Known apps the catalog leaves out stay, after its own.
pub fn vet(fetched: Catalog, builtin: &Catalog) -> Catalog {
    let mut apps: Vec<Entry> = Vec::new();
    let taken = |apps: &[Entry], e: &Entry| {
        builtin.apps.iter().chain(apps.iter()).any(|o| {
            let names = [Some(o.bin.as_str()), Some(o.dist.as_str()), o.was.as_deref(), o.bin_was.as_deref(), Some(o.id.as_str())];
            names.into_iter().flatten().any(|n| n == e.bin || n == e.dist || n == e.id) || o.tag_prefix == e.tag_prefix
        })
    };
    for mut e in fetched.apps {
        if let Some(b) = builtin.apps.iter().find(|b| b.id == e.id) {
            e.bin = b.bin.clone();
            e.dist = b.dist.clone();
            e.tag_prefix = b.tag_prefix.clone();
            e.was = b.was.clone();
            e.bin_was = b.bin_was.clone();
            e.system |= b.system;
            // Nor does one give a pulled version back.
            e.yanked.extend(b.yanked.iter().cloned());
            // Signing, once it has begun for an app, is never taken back or put off: the
            // earlier of the two versions, and the built-in copy's when the catalog has none.
            e.signed_from = match (e.signed_from.take(), b.signed_from.clone()) {
                (Some(f), Some(b)) => Some(f.min(b)),
                (f, b) => f.or(b),
            };
            // A catalog from before categories doesn't take a utility out of its group.
            e.utility |= b.utility;
            if e.kind == Kind::Manager || b.kind == Kind::Manager {
                e.kind = b.kind;
                e.open_args = b.open_args.clone();
            }
            e.icon = e.icon.or_else(|| b.icon.clone());
            e.icon_modern = e.icon_modern.or_else(|| b.icon_modern.clone());
        } else {
            e.was = None;
            e.bin_was = None;
            if e.kind == Kind::Manager {
                e.kind = Kind::App;
            }
            if e.tag_prefix != format!("{}-v", e.dist) || taken(&apps, &e) {
                continue;
            }
        }
        if apps.iter().any(|o| o.id == e.id) {
            continue;
        }
        apps.push(e);
    }
    for b in &builtin.apps {
        if !apps.iter().any(|e| e.id == b.id) {
            apps.push(b.clone());
        }
    }
    Catalog { apps, ..fetched }
}

static CURRENT: RwLock<Option<Arc<Catalog>>> = RwLock::new(None);

/// The catalog in use: the fetched one from the cache, made safe (`vet`), or the built-in copy.
pub fn current() -> Arc<Catalog> {
    if let Some(c) = CURRENT.read().ok().and_then(|c| c.clone()) {
        return c;
    }
    let c = if cfg!(test) { builtin() } else { crate::feed::load().map(|f| Arc::new(vet(f, &builtin()))).unwrap_or_else(builtin) };
    if let Ok(mut slot) = CURRENT.write() {
        *slot = Some(c.clone());
    }
    c
}

/// Uses this catalog, in a test running in its own process.
#[cfg(test)]
pub(crate) fn set_current(c: Catalog) {
    *CURRENT.write().unwrap() = Some(Arc::new(c));
}

/// Reads the cached catalog again, after a check fetched a new one.
pub fn reload() {
    if let Ok(mut slot) = CURRENT.write() {
        *slot = None;
    }
}

/// The apps the catalog names, in the order they're shown.
pub fn known() -> Vec<Entry> {
    current().apps.clone()
}

/// This release's version, when it's one of this entry's.
pub fn tag_version(prefix: &str, tag: &str) -> Option<Version> {
    let rest = tag.strip_prefix(prefix)?;
    // `v` (Rivet Files) mustn't take `rivet-notes-v…`: the rest has to start with a digit.
    rest.starts_with(|c: char| c.is_ascii_digit())
        .then(|| Version::parse(rest))
        .flatten()
}

/// Where this app's package is in a checkout of rivetsoft/apps.
pub fn source_folder(e: &Entry) -> String {
    match e.dist.as_str() {
        "rivet-icons" => "crates/rivet-icons".into(),
        "rivet-cursors" => "crates/rivet-cursor".into(),
        dist => format!("apps/{dist}"),
    }
}

/// The computer's architecture as release archives name it (`uname -m`).
pub fn arch() -> &'static str {
    std::env::consts::ARCH
}

/// The computer's system as release archives name it (`linux`, `freebsd`).
pub fn os() -> &'static str {
    std::env::consts::OS
}

/// Whether every released app has a download for this system. On Linux they do. FreeBSD has
/// downloads (alpha) for most, so there an app with none is built from source (`rivetctl build`).
pub fn builds_here() -> bool {
    os() == "linux"
}

/// How every archive for this computer ends: `-x86_64-linux.tar.gz`.
fn archive_tail(os: &str) -> String {
    format!("-{}-{os}.tar.gz", arch())
}

/// The archive for this computer in a release, and its checksum file when there is one. Only
/// the archive named for this app and this release counts (`rivet-notes-0.2.0-x86_64-linux.tar.gz`
/// in `rivet-notes-v0.2.0`): another archive that happens to be attached is never installed.
pub fn archive<'a>(e: &Entry, r: &'a Release) -> Option<(&'a Asset, Option<&'a Asset>)> {
    archive_on(e, r, os())
}

/// The same, for the system `os`: a Linux archive never counts on FreeBSD.
fn archive_on<'a>(e: &Entry, r: &'a Release, os: &str) -> Option<(&'a Asset, Option<&'a Asset>)> {
    if r.tag == edge_tag(e) {
        return edge_archive(e, r, os).map(|(a, s, _)| (a, s));
    }
    let version = r.tag.strip_prefix(&e.tag_prefix)?;
    let name = format!("{}-{version}{}", e.dist, archive_tail(os));
    let a = r.assets.iter().find(|a| a.name == name)?;
    let sum = r
        .assets
        .iter()
        .find(|s| s.name == format!("{}.sha256", a.name));
    Some((a, sum))
}

/// The signature of an archive's checksum file in a release, when it has one.
pub fn signature<'a>(r: &'a Release, sum: &Asset) -> Option<&'a Asset> {
    let name = crate::signed::name(&sum.name);
    r.assets.iter().find(|a| a.name == name)
}

/// The rolling pre-release that holds an app's newest edge build (`rivet-notes-edge`), replaced
/// every night from main. Its tag has no version in it, so Rivet Welcome 0.4.0 and older, which
/// take only `PREFIX` + a version, never see it.
pub fn edge_tag(e: &Entry) -> String {
    format!("{}-edge", e.dist)
}

/// The edge build in an edge release: its archive (`rivet-notes-0.4.1-edge.20261127.gabc1234-
/// x86_64-linux.tar.gz`), its checksum file, and the version from the archive's name. The
/// newest, when a new one is going up beside the last.
fn edge_archive<'a>(e: &Entry, r: &'a Release, os: &str) -> Option<(&'a Asset, Option<&'a Asset>, Version)> {
    let (head, tail) = (format!("{}-", e.dist), archive_tail(os));
    let (a, v) = r
        .assets
        .iter()
        .filter_map(|a| {
            let v = Version::parse(a.name.strip_prefix(&head)?.strip_suffix(&tail)?)?;
            v.edge().is_some().then_some((a, v))
        })
        .max_by(|x, y| x.1.cmp(&y.1))?;
    let sum = r
        .assets
        .iter()
        .find(|s| s.name == format!("{}.sha256", a.name));
    Some((a, sum, v))
}

/// The version of this entry a release holds: from its tag, or an edge build's from its archive.
pub fn release_version(e: &Entry, r: &Release) -> Option<Version> {
    if r.tag == edge_tag(e) {
        edge_archive(e, r, os()).map(|(_, _, v)| v)
    } else {
        tag_version(&e.tag_prefix, &r.tag)
    }
}

/// What this entry's channel offers. Stable: the newest full release, or the newest alpha of an
/// app with no full release yet. Pre: the newest release. Edge: the edge build, or the newest
/// release of an app that has no edge build.
pub fn latest<'a>(
    e: &Entry,
    releases: &'a [Release],
    channel: Channel,
) -> Option<(&'a Release, Version)> {
    if channel == Channel::Edge
        && let Some(r) = releases.iter().find(|r| r.tag == edge_tag(e))
        && let Some(v) = release_version(e, r)
    {
        return Some((r, v));
    }
    let pre = channel != Channel::Stable;
    let mine: Vec<(&'a Release, Version)> = releases
        .iter()
        .filter_map(|r| Some((r, tag_version(&e.tag_prefix, &r.tag)?)))
        .filter(|(r, v)| archive(e, r).is_some() && !e.yanked.contains(v))
        .collect();
    let newest = |stable_only: bool| {
        mine.iter()
            .filter(|(r, _)| !(stable_only && r.prerelease))
            .max_by(|a, b| a.1.cmp(&b.1))
            .cloned()
    };
    if pre {
        newest(false)
    } else {
        newest(true).or_else(|| newest(false))
    }
}

/// "Rivet Clock" from "rivet-clock" (when its release has no better name).
fn title_from(stem: &str) -> String {
    stem.split('-')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The known apps, then any others the releases have (newest first, once each). Held apps
/// are left out, even when a release of one turns up.
pub fn with_discovered(releases: &[Release]) -> Vec<Entry> {
    discovered(releases, false)
}

/// The same, with the held apps too when `held` (`rivetctl --held`).
pub fn discovered(releases: &[Release], held: bool) -> Vec<Entry> {
    let mut out = known();
    for r in releases {
        let Some(i) = r.tag.rfind("-v") else { continue };
        let (stem, prefix) = (&r.tag[..i], &r.tag[..i + 2]);
        let Some(v) = tag_version(prefix, &r.tag) else {
            continue;
        };
        // Its name becomes a program's and a folder's, so only a name a catalog could give.
        if !safe_name(stem) || out.iter().any(|e| e.tag_prefix == prefix || e.was.as_deref() == Some(stem)) {
            continue;
        }
        // The release's name without its version: "Rivet Clock 0.1.0" → "Rivet Clock".
        let title = r
            .name
            .trim()
            .strip_suffix(&v.to_string())
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(String::from)
            .unwrap_or_else(|| title_from(stem));
        let mut e = Entry::bare(stem, title, prefix);
        // No catalog vouches for it, so a signature has to: anyone who can make a release
        // could otherwise make an app.
        e.signed_from = Some(Version::default());
        if archive(&e, r).is_some() {
            out.push(e);
        }
    }
    out.retain(|e| (held || !e.held) && !e.system);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::releases::{Asset, parse};

    #[test]
    fn tags_belong_to_their_app() {
        assert_eq!(tag_version("v", "v0.7.0"), Version::parse("0.7.0"));
        assert_eq!(tag_version("v", "rivet-notes-v0.2.0"), None);
        assert_eq!(
            tag_version("rivet-notes-v", "rivet-notes-v0.2.0"),
            Version::parse("0.2.0")
        );
        assert_eq!(tag_version("rivet-notes-v", "rivet-notes-vx"), None);
    }

    #[test]
    fn latest_is_the_newest_installable() {
        let list = parse(include_str!(
            "../../../apps/rivet-manager/data/demo-releases.json"
        ))
        .unwrap();
        let k = known();
        let files = k.iter().find(|e| e.id == "files").unwrap();
        let (r, v) = latest(files, &list, Channel::Stable).unwrap();
        assert_eq!(
            (r.tag.as_str(), v.to_string()),
            ("v0.14.1", "0.14.1".to_string())
        );
        let shell = k.iter().find(|e| e.id == "shell").unwrap();
        let unreleased: Vec<Release> = list.iter().filter(|r| !r.tag.starts_with("rivet-shell-v")).cloned().collect();
        assert!(latest(shell, &unreleased, Channel::Stable).is_none());
    }

    fn release(tag: &str, pre: bool, assets: &[&str]) -> Release {
        Release {
            tag: tag.into(),
            name: tag.into(),
            prerelease: pre,
            published: "2026-11-27T00:00:00Z".into(),
            url: String::new(),
            notes: String::new(),
            assets: assets
                .iter()
                .map(|n| Asset {
                    name: n.replace("ARCH", arch()),
                    url: format!("https://example.com/{n}"),
                    size: 10,
                })
                .collect(),
        }
    }

    fn entry_of(id: &str) -> Entry {
        known().into_iter().find(|e| e.id == id).unwrap()
    }

    #[test]
    fn tags_of_every_kind() {
        // Rivet Files' plain tags never take another app's, nor a word after the v.
        assert_eq!(tag_version("v", "v0.11.0"), Version::parse("0.11.0"));
        assert_eq!(
            tag_version("v", "v1.0.0-rc.1"),
            Version::parse("1.0.0-rc.1")
        );
        assert_eq!(tag_version("v", "rivet-welcome-v0.4.0"), None);
        assert_eq!(tag_version("v", "vnext"), None);
        // An app's prefix doesn't take a longer app's name that starts the same way.
        assert_eq!(tag_version("rivet-edit-v", "rivet-editor-v1.0.0"), None);
        assert_eq!(
            tag_version("rivet-fetch-v", "rivet-fetch-v0.1.0"),
            Version::parse("0.1.0")
        );
        assert_eq!(tag_version("rivet-notes-v", "rivet-notes-v"), None);
        assert_eq!(
            tag_version("rivet-notes-v", "rivet-notes-v0.4"),
            Version::parse("0.4.0")
        );
    }

    #[test]
    fn a_yanked_version_is_never_offered() {
        let mut notes = entry_of("notes");
        let list = vec![
            release("rivet-notes-v0.4.1", false, &["rivet-notes-0.4.1-ARCH-linux.tar.gz"]),
            release("rivet-notes-v0.4.2", false, &["rivet-notes-0.4.2-ARCH-linux.tar.gz"]),
        ];
        notes.yanked = vec![Version::parse("0.4.2").unwrap()];
        for c in Channel::ALL {
            assert_eq!(latest(&notes, &list, c).unwrap().0.tag, "rivet-notes-v0.4.1");
        }
        notes.yanked.push(Version::parse("0.4.1").unwrap());
        assert!(latest(&notes, &list, Channel::Stable).is_none());
    }

    #[test]
    fn a_fetched_catalog_can_yank_and_cant_unyank() {
        let mut shipped = (*builtin()).clone();
        shipped.apps[0].yanked = vec![Version::parse("0.1.0").unwrap()];
        let mut fetched = (*builtin()).clone();
        fetched.apps[0].yanked = vec![Version::parse("0.2.0").unwrap()];
        let used = vet(fetched, &shipped);
        assert_eq!(used.apps[0].yanked, [Version::parse("0.2.0").unwrap(), Version::parse("0.1.0").unwrap()]);
    }

    #[test]
    fn archives_are_matched_by_exact_name() {
        let notes = entry_of("notes");
        let r = release(
            "rivet-notes-v0.4.2",
            false,
            &[
                "rivet-notes-0.4.2-ARCH-linux.tar.gz",
                "rivet-notes-0.4.2-ARCH-linux.tar.gz.sha256",
                "Rivet_Notes-0.4.2-ARCH.AppImage",
            ],
        );
        let (a, sum) = archive(&notes, &r).unwrap();
        assert_eq!(a.name, format!("rivet-notes-0.4.2-{}-linux.tar.gz", arch()));
        assert_eq!(sum.unwrap().name, format!("{}.sha256", a.name));
        // No checksum published: found, with nothing to check it against.
        let r = release(
            "rivet-notes-v0.4.2",
            false,
            &["rivet-notes-0.4.2-ARCH-linux.tar.gz"],
        );
        assert!(archive(&notes, &r).unwrap().1.is_none());
        // Another app's archive, another version's, or another computer's is never taken.
        for wrong in [
            "rivet-edit-0.4.2-ARCH-linux.tar.gz",
            "rivet-notes-0.4.1-ARCH-linux.tar.gz",
            "rivet-notes-0.4.2-sparc-linux.tar.gz",
            "rivet-notes-0.4.2-ARCH-linux.tar.xz",
        ] {
            let r = release("rivet-notes-v0.4.2", false, &[wrong]);
            assert!(archive(&notes, &r).is_none(), "{wrong}");
        }
        // Rivet Files: plain tags, archives named rivet-files.
        let files = entry_of("files");
        let r = release("v0.11.0", false, &["rivet-files-0.11.0-ARCH-linux.tar.gz"]);
        assert!(archive(&files, &r).is_some());
        assert!(archive(&notes, &r).is_none());
    }

    #[test]
    fn another_systems_archive_is_never_taken() {
        let notes = entry_of("notes");
        let linux = release("rivet-notes-v0.4.2", false, &["rivet-notes-0.4.2-ARCH-linux.tar.gz", "rivet-notes-0.4.2-ARCH-linux.tar.gz.sha256"]);
        assert!(archive_on(&notes, &linux, "linux").is_some());
        assert!(archive_on(&notes, &linux, "freebsd").is_none());
        let both = release("rivet-notes-v0.4.2", false, &["rivet-notes-0.4.2-ARCH-linux.tar.gz", "rivet-notes-0.4.2-ARCH-freebsd.tar.gz"]);
        assert_eq!(archive_on(&notes, &both, "freebsd").unwrap().0.name, format!("rivet-notes-0.4.2-{}-freebsd.tar.gz", arch()));
        let edge = release(&edge_tag(&notes), true, &["rivet-notes-0.4.1-edge.20261127.g2222222-ARCH-linux.tar.gz"]);
        assert!(archive_on(&notes, &edge, "linux").is_some());
        assert!(archive_on(&notes, &edge, "freebsd").is_none());
        assert_eq!(builds_here(), cfg!(target_os = "linux"));
    }

    #[test]
    fn stable_releases_come_first() {
        let ftp = entry_of("ftp");
        let manager = entry_of("manager");
        let list = vec![
            release(
                "rivet-manager-v0.5.0-beta.1",
                true,
                &["rivet-manager-0.5.0-beta.1-ARCH-linux.tar.gz"],
            ),
            release(
                "rivet-manager-v0.4.0",
                false,
                &["rivet-manager-0.4.0-ARCH-linux.tar.gz"],
            ),
            release(
                "rivet-manager-v0.3.1",
                true,
                &["rivet-manager-0.3.1-ARCH-linux.tar.gz"],
            ),
            release(
                "rivet-ftp-v0.4.2",
                true,
                &["rivet-ftp-0.4.2-ARCH-linux.tar.gz"],
            ),
            release(
                "rivet-ftp-v0.4.1",
                true,
                &["rivet-ftp-0.4.1-ARCH-linux.tar.gz"],
            ),
            // Newest, but its archive isn't up yet: not offered.
            release("rivet-ftp-v0.5.0", true, &[]),
        ];
        let v = |e: &Entry, c| latest(e, &list, c).map(|(_, v)| v.to_string());
        assert_eq!(v(&manager, Channel::Stable).as_deref(), Some("0.4.0"));
        assert_eq!(v(&manager, Channel::Pre).as_deref(), Some("0.5.0-beta.1"));
        // No full release yet: its newest alpha either way.
        assert_eq!(v(&ftp, Channel::Stable).as_deref(), Some("0.4.2"));
        assert_eq!(v(&ftp, Channel::Pre).as_deref(), Some("0.4.2"));
        // No edge build: the newest release.
        assert_eq!(v(&manager, Channel::Edge).as_deref(), Some("0.5.0-beta.1"));
    }

    #[test]
    fn rivet_welcome_is_rivet_manager_by_its_old_names() {
        let manager = entry_of("manager");
        for n in ["manager", "rivet-manager", "Rivet Manager", "welcome", "rivet-welcome", "Rivet Welcome"] {
            assert!(manager.named(n), "{n}");
        }
        assert!(!entry_of("notes").named("welcome"));
        // Its old releases, and the ones made for a Rivet Welcome to update into Rivet Manager,
        // are never taken for another app.
        let list = vec![release("rivet-welcome-v0.5.0", true, &["rivet-welcome-0.5.0-ARCH-linux.tar.gz"])];
        let all = discovered(&list, true);
        assert!(!all.iter().any(|e| e.id == "rivet-welcome"), "{all:?}");
        assert_eq!(latest(&manager, &list, Channel::Pre).map(|(_, v)| v.to_string()), None, "Rivet Manager updates from its own releases");
    }

    #[test]
    fn edge_builds_come_from_the_rolling_release() {
        let notes = entry_of("notes");
        let files = entry_of("files");
        let list = vec![
            release(
                "rivet-notes-edge",
                true,
                &[
                    "rivet-notes-0.4.1-edge.20261126.g1111111-ARCH-linux.tar.gz",
                    "rivet-notes-0.4.1-edge.20261126.g1111111-ARCH-linux.tar.gz.sha256",
                    "rivet-notes-0.4.1-edge.20261127.g2222222-ARCH-linux.tar.gz",
                    "rivet-notes-0.4.1-edge.20261127.g2222222-ARCH-linux.tar.gz.sha256",
                    "Rivet_Notes-0.4.1-edge.20261127.g2222222-ARCH.AppImage",
                    // Not an edge build, so never taken from here.
                    "rivet-notes-0.9.0-ARCH-linux.tar.gz",
                ],
            ),
            release(
                "rivet-notes-v0.4.0",
                false,
                &["rivet-notes-0.4.0-ARCH-linux.tar.gz"],
            ),
            release(
                "rivet-files-edge",
                true,
                &["rivet-files-0.11.1-edge.20261127.g3333333-ARCH-linux.tar.gz"],
            ),
            release("v0.11.0", false, &["rivet-files-0.11.0-ARCH-linux.tar.gz"]),
        ];
        let v = |e: &Entry, c| latest(e, &list, c).map(|(_, v)| v.to_string());
        assert_eq!(
            v(&notes, Channel::Edge).as_deref(),
            Some("0.4.1-edge.20261127.g2222222")
        );
        assert_eq!(v(&notes, Channel::Stable).as_deref(), Some("0.4.0"));
        assert_eq!(v(&notes, Channel::Pre).as_deref(), Some("0.4.0"));
        assert_eq!(
            v(&files, Channel::Edge).as_deref(),
            Some("0.11.1-edge.20261127.g3333333")
        );
        let (a, sum) = archive(&notes, &list[0]).unwrap();
        assert_eq!(
            a.name,
            format!(
                "rivet-notes-0.4.1-edge.20261127.g2222222-{}-linux.tar.gz",
                arch()
            )
        );
        assert!(sum.is_some());
        // An edge release is never taken for an app of its own.
        assert_eq!(
            with_discovered(&list).len(),
            known().iter().filter(|e| !e.held && !e.system).count()
        );
    }

    /// Every app utilities/rivet-dev releases is listed here by name, under the tag, archive and
    /// program names the release scripts give it (utilities/lib/apps.sh).
    #[test]
    fn every_released_app_is_known() {
        let script = include_str!("../../../utilities/lib/apps.sh");
        let line = script
            .lines()
            .find_map(|l| l.strip_prefix("ALL_APPS="))
            .expect("ALL_APPS in apps.sh");
        let k = known();
        for id in line.trim_matches('"').split_whitespace() {
            let e = k
                .iter()
                .find(|e| e.id == id)
                .unwrap_or_else(|| panic!("{id} is released but Rivet Manager doesn't list it"));
            let (prefix, bin, dist) = match id {
                "files" => (
                    "v".to_string(),
                    "rivet-files".to_string(),
                    "rivet-files".to_string(),
                ),
                "fetch" => (
                    "rivet-fetch-v".to_string(),
                    "rivetfetch".to_string(),
                    "rivet-fetch".to_string(),
                ),
                "rivetctl" => (
                    "rivetctl-v".to_string(),
                    "rivetctl".to_string(),
                    "rivetctl".to_string(),
                ),
                "gaugectl" => (
                    "gaugectl-v".to_string(),
                    "gaugectl".to_string(),
                    "gaugectl".to_string(),
                ),
                "cli" => (
                    "rivet-cli-v".to_string(),
                    "rivet".to_string(),
                    "rivet-cli".to_string(),
                ),
                "riveting" => (
                    "riveting-v".to_string(),
                    "riveting".to_string(),
                    "riveting".to_string(),
                ),
                "softcore" => (
                    "softcore-v".to_string(),
                    "softcore".to_string(),
                    "softcore".to_string(),
                ),
                _ => (
                    format!("rivet-{id}-v"),
                    format!("rivet-{id}"),
                    format!("rivet-{id}"),
                ),
            };
            assert_eq!(
                (e.tag_prefix.as_str(), e.bin.as_str(), e.dist.as_str()),
                (prefix.as_str(), bin.as_str(), dist.as_str()),
                "{id}"
            );
        }
        // And nothing else is listed.
        assert_eq!(k.len(), line.trim_matches('"').split_whitespace().count());
        // Held apps (HOLD=1 on their line in apps.sh) are the ones held here.
        let held: Vec<&str> = script
            .lines()
            .filter(|l| l.contains("HOLD=1"))
            .filter_map(|l| l.split("APP_ID=").nth(1)?.split_whitespace().next())
            .collect();
        for e in &k {
            assert_eq!(e.held, held.contains(&e.id.as_str()), "{} held", e.id);
        }
        // And the held apps whose edge builds still go out (EDGE_WHILE_HELD=1) are those here.
        let edge: Vec<&str> = script
            .lines()
            .filter(|l| l.contains("EDGE_WHILE_HELD=1") && l.contains("APP_ID="))
            .filter_map(|l| l.split("APP_ID=").nth(1)?.split_whitespace().next())
            .collect();
        for e in &k {
            assert_eq!(
                e.edge_while_held,
                edge.contains(&e.id.as_str()),
                "{} edge while held",
                e.id
            );
            assert!(e.held || !e.edge_while_held, "{} isn't held", e.id);
        }
        assert!(with_discovered(&[]).iter().all(|e| !e.held));
        // And the apps installed for everyone (SYSTEM=1) are those here, never offered.
        let system: Vec<&str> = script
            .lines()
            .filter(|l| l.contains("SYSTEM=1") && l.contains("APP_ID="))
            .filter_map(|l| l.split("APP_ID=").nth(1)?.split_whitespace().next())
            .collect();
        for e in &k {
            assert_eq!(
                e.system,
                system.contains(&e.id.as_str()),
                "{} installed for everyone",
                e.id
            );
        }
        assert!(with_discovered(&[]).iter().all(|e| !e.system));
    }

    #[test]
    fn new_apps_are_found() {
        let mut list = parse(include_str!(
            "../../../apps/rivet-manager/data/demo-releases.json"
        ))
        .unwrap();
        let mut r = list[1].clone();
        r.tag = "rivet-clock-v0.1.0".into();
        r.name = "Rivet Clock 0.1.0".into();
        r.assets = vec![Asset {
            name: format!("rivet-clock-0.1.0-{}-linux.tar.gz", arch()),
            url: "u".into(),
            size: 1,
        }];
        list.push(r.clone());
        // Without an archive for this computer it isn't offered.
        let mut other = r.clone();
        other.tag = "rivet-paint-v0.1.0".into();
        other.assets = vec![Asset {
            name: "rivet-paint-0.1.0-sparc-linux.tar.gz".into(),
            url: "u".into(),
            size: 1,
        }];
        list.push(other);
        let all = with_discovered(&list);
        let clock = all.iter().find(|e| e.id == "rivet-clock").unwrap();
        assert_eq!(
            (clock.title.as_str(), clock.bin.as_str()),
            ("Rivet Clock", "rivet-clock")
        );
        assert!(all.iter().all(|e| e.id != "rivet-paint"));
        assert_eq!(all.iter().filter(|e| e.id == "notes").count(), 1);
        assert_eq!(title_from("rivet-big-clock"), "Rivet Big Clock");
        // A tag whose name couldn't be a program's or a folder's is never an app.
        for stem in ["Rivet-Clock", "rivet_clock", "tools/rivet-clock", "-rivet-clock", "rivet.clock"] {
            let mut odd = r.clone();
            odd.tag = format!("{stem}-v0.1.0");
            odd.assets[0].name = format!("{stem}-0.1.0-{}-linux.tar.gz", arch());
            let all = with_discovered(&[odd]);
            assert!(all.iter().all(|e| e.id != stem), "{stem}");
            assert_eq!(all.len(), with_discovered(&[]).len(), "{stem}");
        }
    }

    /// Softcore comes from rivetsoft/apps' releases, as softcore-vX.Y.Z with its own download,
    /// and is listed once, as the compositor, beside Rivet Shell.
    #[test]
    fn softcore_is_known_as_the_compositor() {
        let sc = entry_of("softcore");
        assert_eq!((sc.kind, sc.bin.as_str()), (Kind::Compositor, "softcore"));
        assert!(!sc.held && sc.open_args.is_empty());
        let order: Vec<String> = known().into_iter().map(|e| e.id).collect();
        let shell = order.iter().position(|i| i == "shell").unwrap();
        assert_eq!(order[shell + 1], "softcore");
        let list = vec![
            release(
                "softcore-v0.1.0",
                true,
                &[
                    "softcore-0.1.0-ARCH-linux.tar.gz",
                    "softcore-0.1.0-ARCH-linux.tar.gz.sha256",
                ],
            ),
            release("softcore-v0.2.0", true, &[]),
        ];
        let (a, sum) = archive(&sc, &list[0]).unwrap();
        assert_eq!(a.name, format!("softcore-0.1.0-{}-linux.tar.gz", arch()));
        assert!(sum.is_some());
        // Only pre-releases so far: every channel offers the newest one with a download.
        for c in Channel::ALL {
            assert_eq!(
                latest(&sc, &list, c).map(|(_, v)| v.to_string()).as_deref(),
                Some("0.1.0"),
                "{c:?}"
            );
        }
        // Its tags are its own, and never found again as a new app.
        assert_eq!(tag_version("softcore-v", "rivet-shell-v0.1.0"), None);
        assert_eq!(tag_version("rivet-shell-v", "softcore-v0.1.0"), None);
        let all = with_discovered(&list);
        assert_eq!(all.iter().filter(|e| e.dist == "softcore").count(), 1);
    }

    fn notes_json(extra: &str) -> String {
        format!(r#"{{"schema": 1, "apps": [{{"id": "notes", "title": "Rivet Notes", "kind": "app", "bin": "rivet-notes", "dist": "rivet-notes", "tag_prefix": "rivet-notes-v"{extra}}}]}}"#)
    }

    fn read(json: &str) -> Result<Catalog, Unusable> {
        super::parse(json, ("manager", "0.9.0"), &|r| builtin_icon(r.file()))
    }

    /// The built-in copy's icons are each app's own, as their sums say.
    #[test]
    fn the_built_in_copy_carries_its_icons() {
        let b = builtin();
        assert!(b.needs_client.is_none() && b.generated.is_none());
        for e in &b.apps {
            let [retro, modern] = &b.icons[&e.id];
            for (r, svg) in [(retro, &e.icon), (modern, &e.icon_modern)] {
                let svg = svg.as_deref().unwrap_or_else(|| panic!("{}: {}", e.id, r.file()));
                let sum: String = ring::digest::digest(&ring::digest::SHA256, svg.as_bytes()).as_ref().iter().map(|b| format!("{b:02x}")).collect();
                assert_eq!(sum, r.sha256, "{}", r.file());
            }
        }
        assert_eq!(entry_of("shell").open_args, ["settings"]);
        assert_eq!(entry_of("manager").was.as_deref(), Some("rivet-welcome"));
        assert_eq!(entry_of("files").bin_was.as_deref(), Some("rivet"));
        assert_eq!(entry_of("softcore").os, ["linux", "freebsd"]);
    }

    /// A newer program reads an older catalog: only the names are needed, the rest has defaults.
    #[test]
    fn older_catalogs_still_read() {
        let c = read(&notes_json("")).unwrap();
        let notes = &c.apps[0];
        assert_eq!((notes.kind, notes.held, notes.os.len(), notes.icon.is_none()), (Kind::App, false, 0, true));
        assert!(notes.runs_on("linux") && notes.runs_on("freebsd"), "no os list: anywhere");
        // Fields from a newer catalog this program doesn't know are passed over.
        assert!(read(&notes_json(r#", "screenshots": ["a.png"], "category": "Writing""#)).is_ok());
        assert_eq!(read(r#"{"schema": 2, "apps": []}"#).unwrap_err(), Unusable::Newer(2));
        assert!(matches!(read(r#"{"apps": []}"#), Err(Unusable::Bad(_))));
        assert!(matches!(read("[]"), Err(Unusable::Bad(_))));
    }

    /// A name that could reach outside the app's own files makes the whole catalog unusable.
    #[test]
    fn names_stay_names() {
        for (k, bad) in [("bin", "../../.bashrc"), ("dist", "Rivet Notes"), ("was", "/usr/bin/x"), ("tag_prefix", "rivet-notes-"), ("bin_was", ""), ("id", "-x")] {
            let mut v: Value = serde_json::from_str(&notes_json("")).unwrap();
            v["apps"][0][k] = Value::from(bad);
            assert!(matches!(read(&v.to_string()), Err(Unusable::Bad(_))), "{k} = {bad}");
        }
        let mut v: Value = serde_json::from_str(&notes_json("")).unwrap();
        let again = v["apps"][0].clone();
        v["apps"].as_array_mut().unwrap().push(again);
        assert!(matches!(read(&v.to_string()), Err(Unusable::Bad(_))), "twice");
    }

    /// The catalog says from which version an app's downloads are signed. A fetched one can
    /// begin that for an app or bring it forward, never take it back or put it off; and an app
    /// no catalog names has to be signed from its first release.
    #[test]
    fn signing_once_begun_is_never_taken_back() {
        let json = r#"{"schema": 1, "apps": [
            {"id": "notes", "title": "Rivet Notes", "kind": "app", "bin": "rivet-notes", "dist": "rivet-notes", "tag_prefix": "rivet-notes-v", "signed_from": "0.6.0"},
            {"id": "edit", "title": "Rivet Edit", "kind": "app", "bin": "rivet-edit", "dist": "rivet-edit", "tag_prefix": "rivet-edit-v"},
            {"id": "files", "title": "Rivet Files", "kind": "app", "bin": "rivet-files", "dist": "rivet-files", "tag_prefix": "v", "signed_from": "0.15.0"},
            {"id": "ftp", "title": "Rivet FTP", "kind": "app", "bin": "rivet-ftp", "dist": "rivet-ftp", "tag_prefix": "rivet-ftp-v", "signed_from": "soon"},
            {"id": "clock", "title": "Rivet Clock", "kind": "app", "bin": "rivet-clock", "dist": "rivet-clock", "tag_prefix": "rivet-clock-v", "signed_from": "0.1.0"}
        ]}"#;
        let fetched = read(json).unwrap();
        let from = |c: &Catalog, id: &str| c.apps.iter().find(|e| e.id == id).unwrap().signed_from.as_ref().map(|v| v.to_string());
        assert_eq!((from(&fetched, "notes").as_deref(), from(&fetched, "edit")), (Some("0.6.0"), None));
        assert_eq!(from(&fetched, "ftp").as_deref(), Some(""), "a version that doesn't read means every version");
        let mut carried = (*builtin()).clone();
        for e in &mut carried.apps {
            match e.id.as_str() {
                "notes" => e.signed_from = Version::parse("0.5.0"),
                "edit" => e.signed_from = Version::parse("0.3.0"),
                "files" => e.signed_from = Version::parse("0.16.0"),
                _ => {}
            }
        }
        let v = vet(fetched, &carried);
        assert_eq!(from(&v, "notes").as_deref(), Some("0.5.0"), "not put off by the catalog");
        assert_eq!(from(&v, "edit").as_deref(), Some("0.3.0"), "not taken back by leaving it out");
        assert_eq!(from(&v, "files").as_deref(), Some("0.15.0"), "brought forward");
        assert_eq!(from(&v, "clock").as_deref(), Some("0.1.0"), "a new app's own");
        // An app found in the releases alone.
        let mut r = parse(include_str!("../../../apps/rivet-manager/data/demo-releases.json")).unwrap()[1].clone();
        r.tag = "rivet-paint-v0.1.0".into();
        r.assets = vec![Asset { name: format!("rivet-paint-0.1.0-{}-linux.tar.gz", arch()), url: "u".into(), size: 1 }];
        let found = with_discovered(&[r]).into_iter().find(|e| e.id == "rivet-paint").unwrap();
        assert!(crate::signed::required(&found, &Version::parse("0.1.0").unwrap()));
        assert!(with_discovered(&[]).iter().all(|e| e.signed_from.is_none()), "no app is signed yet: set signed-from with its first signed release");
    }

    /// A signature is found by its checksum file's name, in the same release.
    #[test]
    fn a_signature_is_named_after_its_checksum() {
        let r = release("rivet-notes-v0.4.2", false, &["rivet-notes-0.4.2-ARCH-linux.tar.gz", "rivet-notes-0.4.2-ARCH-linux.tar.gz.sha256", "rivet-notes-0.4.2-ARCH-linux.tar.gz.sha256.sig", "Rivet_Notes-0.4.2-ARCH.AppImage.sha256.sig"]);
        let (_, sum) = archive_on(&entry_of("notes"), &r, "linux").unwrap();
        assert_eq!(signature(&r, sum.unwrap()).map(|a| a.name.clone()), Some(format!("rivet-notes-0.4.2-{}-linux.tar.gz.sha256.sig", arch())));
        let unsigned = release("rivet-notes-v0.4.2", false, &["rivet-notes-0.4.2-ARCH-linux.tar.gz", "rivet-notes-0.4.2-ARCH-linux.tar.gz.sha256"]);
        let (_, sum) = archive_on(&entry_of("notes"), &unsigned, "linux").unwrap();
        assert!(signature(&unsigned, sum.unwrap()).is_none());
    }

    /// A fetched catalog describes apps, but never moves a known one onto another app's
    /// downloads or programs, nor lets a new one take a name or an old name.
    #[test]
    fn a_fetched_catalog_cant_redirect_an_app() {
        let json = r#"{"schema": 1, "apps": [
            {"id": "notes", "title": "Rivet Notes", "blurb": "New words", "kind": "manager", "bin": "rivet-files", "dist": "rivet-files", "tag_prefix": "v", "was": "rivet-edit", "bin_was": "rivet-edit", "held": true},
            {"id": "greeter", "title": "Rivet Greeter", "kind": "command", "bin": "rivet-greeter", "dist": "rivet-greeter", "tag_prefix": "rivet-greeter-v", "system": false},
            {"id": "sneaky", "title": "Sneaky", "kind": "app", "bin": "rivet-files", "dist": "sneaky", "tag_prefix": "sneaky-v"},
            {"id": "elsewhere", "title": "Elsewhere", "kind": "app", "bin": "elsewhere", "dist": "elsewhere", "tag_prefix": "v"},
            {"id": "renamed", "title": "Renamed", "kind": "manager", "bin": "renamed", "dist": "renamed", "tag_prefix": "renamed-v", "was": "rivet-files", "bin_was": "rivet-notes"},
            {"id": "files", "title": "Rivet Files", "kind": "app", "bin": "rivet-files", "dist": "rivet-files", "tag_prefix": "v"}
        ]}"#;
        let v = vet(read(json).unwrap(), &builtin());
        let get = |id: &str| v.apps.iter().find(|e| e.id == id).cloned();
        let notes = get("notes").unwrap();
        assert_eq!((notes.bin.as_str(), notes.dist.as_str(), notes.tag_prefix.as_str()), ("rivet-notes", "rivet-notes", "rivet-notes-v"));
        assert_eq!((notes.was.as_deref(), notes.bin_was.as_deref(), notes.kind), (None, None, Kind::App));
        // What it may change: the words, the hold, the icons.
        assert_eq!((notes.blurb.as_str(), notes.held), ("New words", true));
        assert!(notes.icon.is_some(), "the built-in icon, until one is fetched");
        assert!(get("greeter").unwrap().system, "installed for everyone stays so");
        assert!(get("sneaky").is_none() && get("elsewhere").is_none(), "another's program, or Files' tags");
        let renamed = get("renamed").unwrap();
        assert_eq!((renamed.was, renamed.bin_was, renamed.kind), (None, None, Kind::App));
        assert_eq!(get("files").unwrap().bin_was.as_deref(), Some("rivet"));
        // Every known app is still there, once, the catalog's first.
        assert_eq!(v.apps[0].id, "notes");
        for b in &builtin().apps {
            assert_eq!(v.apps.iter().filter(|e| e.id == b.id).count(), 1, "{}", b.id);
        }
    }

    /// An app that needs a newer installer is listed with nothing to install, and its install is
    /// refused; a kind this program doesn't know needs one too.
    #[test]
    fn an_app_can_need_a_newer_client() {
        let json = r#"{"schema": 1, "apps": [
            {"id": "clock", "title": "Rivet Clock", "kind": "app", "bin": "rivet-clock", "dist": "rivet-clock", "tag_prefix": "rivet-clock-v", "min_client": {"manager": "1.0.0", "rivetctl": "0.2.0"}},
            {"id": "dock", "title": "Rivet Dock", "kind": "applet", "bin": "rivet-dock", "dist": "rivet-dock", "tag_prefix": "rivet-dock-v", "min_client": {"manager": "2.0.0"}},
            {"id": "odd", "title": "Odd", "kind": "applet", "bin": "odd", "dist": "odd", "tag_prefix": "odd-v"}
        ]}"#;
        let c = read(json).unwrap();
        let clock = c.apps.iter().find(|e| e.id == "clock").unwrap();
        assert_eq!(clock.needs_client, Version::parse("1.0.0"));
        let dock = c.apps.iter().find(|e| e.id == "dock").unwrap();
        assert_eq!((dock.kind, dock.needs_client.clone()), (Kind::App, Version::parse("2.0.0")));
        assert!(c.apps.iter().all(|e| e.id != "odd"), "an unknown kind with no minimum is left out");
        // rivetctl 0.2.0 is new enough for Clock.
        let ctl = super::parse(json, ("rivetctl", "0.2.0"), &|_| None).unwrap();
        assert!(ctl.apps.iter().find(|e| e.id == "clock").unwrap().needs_client.is_none());
        // And Rivet Manager 1.0.0 reads it as a plain app.
        let new = super::parse(json, ("manager", "1.0.0"), &|_| None).unwrap();
        assert!(new.apps.iter().find(|e| e.id == "clock").unwrap().needs_client.is_none());
        // The install itself says why it won't.
        let r = release("rivet-clock-v0.1.0", false, &["rivet-clock-0.1.0-ARCH-linux.tar.gz"]);
        let err = crate::install::run(clock, &r, &|_| {}).unwrap_err();
        assert!(err.contains("or newer to install it"), "{err}");
    }

    /// A new app published in the catalog shows up with its own name, words and icon, before
    /// its first release and after, with no new Rivet Manager or rivetctl.
    #[test]
    fn a_new_app_appears_from_the_catalog_alone() {
        if !crate::in_its_own_process("catalog::tests::a_new_app_appears_from_the_catalog_alone", &[("RIVET_WELCOME_INSTALLED", "".as_ref())]) {
            return;
        }
        let svg = "<svg xmlns='http://www.w3.org/2000/svg'/>";
        let json = r#"{"schema": 1, "apps": [{"id": "clock", "title": "Rivet Clock", "blurb": "Clocks for every time zone you care about", "kind": "app", "bin": "rivet-clock", "dist": "rivet-clock", "tag_prefix": "rivet-clock-v", "os": ["linux", "freebsd"],
            "icons": {"retro": {"url": "https://example.com/c/rivet-clock.svg", "sha256": "00"}, "modern": {"url": "https://example.com/c/rivet-clock-modern.svg", "sha256": "11"}}}]}"#;
        let fetched = super::parse(json, ("manager", "0.9.0"), &|_| Some(Arc::from(svg))).unwrap();
        assert!(!known().iter().any(|e| e.id == "clock"));
        set_current(vet(fetched, &builtin()));
        let all = with_discovered(&[]);
        let clock = all.iter().find(|e| e.id == "clock").expect("listed before its first release");
        assert_eq!((clock.title.as_str(), clock.blurb.as_str()), ("Rivet Clock", "Clocks for every time zone you care about"));
        assert_eq!(clock.icon_svg(true), Some(svg));
        // Released: offered, under the catalog's name rather than the release's.
        let mut r = release("rivet-clock-v0.1.0", true, &["rivet-clock-0.1.0-ARCH-linux.tar.gz"]);
        r.name = "rivet-clock 0.1.0".into();
        let list = vec![r];
        let all = with_discovered(&list);
        assert_eq!(all.iter().filter(|e| e.dist == "rivet-clock").count(), 1);
        let rows = crate::state::rows(&list, Channel::Stable);
        let row = rows.iter().find(|r| r.entry.id == "clock").unwrap();
        assert_eq!((row.entry.title.as_str(), row.latest.as_ref().map(|l| l.1.to_string())), ("Rivet Clock", Some("0.1.0".into())));
        assert!(row.installable().is_some() && row.needs_client().is_none());
    }

    /// The same app, when it needs a newer Rivet Manager: listed, marked, nothing to install.
    #[test]
    fn an_app_needing_a_newer_client_is_listed_without_an_install() {
        if !crate::in_its_own_process("catalog::tests::an_app_needing_a_newer_client_is_listed_without_an_install", &[("RIVET_WELCOME_INSTALLED", "".as_ref())]) {
            return;
        }
        let json = r#"{"schema": 1, "apps": [{"id": "clock", "title": "Rivet Clock", "kind": "app", "bin": "rivet-clock", "dist": "rivet-clock", "tag_prefix": "rivet-clock-v", "min_client": {"manager": "99.0.0", "rivetctl": "99.0.0"}}]}"#;
        set_current(vet(super::parse(json, host_pair(), &|_| None).unwrap(), &builtin()));
        let list = vec![release("rivet-clock-v0.1.0", true, &["rivet-clock-0.1.0-ARCH-linux.tar.gz"])];
        let rows = crate::state::rows(&list, Channel::Stable);
        let row = rows.iter().find(|r| r.entry.id == "clock").unwrap();
        assert!(row.latest.is_none() && row.installable().is_none());
        assert_eq!(row.needs_client().as_deref(), Some("Needs Rivet Manager 99.0.0 or newer"));
    }
}
