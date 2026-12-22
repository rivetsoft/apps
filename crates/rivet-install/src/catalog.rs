//! What can be installed: the Rivet apps this program knows about, plus any new one that shows
//! up in the releases (a tag `NAME-vX.Y.Z` with a Linux archive for this computer), so a new
//! app is installable here the day it's released, before Rivet Manager itself knows its name.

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
    /// What "Open" runs the program with.
    pub open_args: Vec<String>,
    /// Its icon, Retro (`data/PROGRAM.svg`), for an app this catalog knows.
    pub icon: Option<&'static str>,
    /// Its Modern icon (`data/PROGRAM-modern.svg`).
    pub icon_modern: Option<&'static str>,
    /// Held back from release (HOLD=1 in utilities/lib/apps.sh): known here, never offered.
    pub held: bool,
    /// Held, but its nightly edge builds go out (EDGE_WHILE_HELD=1 in utilities/lib/apps.sh):
    /// offered to people on the Edge channel only.
    pub edge_while_held: bool,
    /// Installed for everyone, as root, by the install.sh in its download (SYSTEM=1 in
    /// utilities/lib/apps.sh: Rivet Greeter, which greetd's own user runs, so a copy in someone's
    /// ~/.local/bin is no use to it): known here, never offered, and named with how to install it.
    pub system: bool,
    /// Its name before a rename (Rivet Manager was rivet-welcome): an install from then is found
    /// and updated, and its old releases aren't taken for another app.
    pub was: Option<&'static str>,
    /// Its program's name before only the program was renamed (Rivet Files' was `rivet`): an
    /// install from then is found and updated, and the old program goes once the new one is in.
    pub bin_was: Option<&'static str>,
    /// Builds and runs on Linux only (Softcore: its session, DRM and input code are Linux's), so
    /// it isn't listed on another system.
    pub linux_only: bool,
}

impl Entry {
    /// Its icon for a style: Modern's when `modern` and it has one, else Retro's.
    pub fn icon_svg(&self, modern: bool) -> Option<&'static str> {
        if modern { self.icon_modern.or(self.icon) } else { self.icon }
    }

    /// Its icon for a style, drawn `px` pixels square: Burrow Bubble's Retro icon is drawn for 64 px
    /// and up, and its Modern one below that.
    pub fn icon_svg_at(&self, modern: bool, px: u32) -> Option<&'static str> {
        self.icon_svg(modern || (px < 64 && self.dist == "burrow-bubble"))
    }

    /// Whether a name someone typed is this app's: its id, program, archive name or title, now
    /// or before a rename.
    pub fn named(&self, name: &str) -> bool {
        let n = name.trim().to_lowercase();
        let before = self.was.is_some_and(|w| n == w || w.strip_prefix("rivet-") == Some(n.as_str()) || n == w.replace('-', " "));
        before || self.id == n || self.bin == n || self.dist == n || self.title.to_lowercase() == n
    }
}

/// An app's icons, Retro and Modern, from its `data/` folder.
macro_rules! icons {
    ($dir:literal, $program:literal) => {
        (include_str!(concat!("../../../apps/", $dir, "/data/", $program, ".svg")), include_str!(concat!("../../../apps/", $dir, "/data/", $program, "-modern.svg")))
    };
}

#[allow(clippy::too_many_arguments)]
fn entry(
    id: &str,
    title: &str,
    bin: &str,
    dist: &str,
    tag_prefix: &str,
    blurb: &str,
    kind: Kind,
    icon: (&'static str, &'static str),
) -> Entry {
    Entry {
        id: id.into(),
        title: title.into(),
        bin: bin.into(),
        dist: dist.into(),
        tag_prefix: tag_prefix.into(),
        blurb: blurb.into(),
        kind,
        open_args: if kind == Kind::Shell {
            vec!["settings".into()]
        } else {
            Vec::new()
        },
        icon: Some(icon.0),
        icon_modern: Some(icon.1),
        held: false,
        edge_while_held: false,
        system: false,
        was: None,
        bin_was: None,
        linux_only: false,
    }
}

/// The apps Rivet Manager knows by name, in the order they're shown.
pub fn known() -> Vec<Entry> {
    vec![
        // Its program was `rivet` until 0.13.0; its tags and downloads kept their names.
        Entry {
            bin_was: Some("rivet"),
            ..entry(
                "files",
                "Rivet Files",
                "rivet-files",
                "rivet-files",
                "v",
                "The file manager your friends will want",
                Kind::App,
                icons!("rivet-files", "rivet-files"),
            )
        },
        entry(
            "notes",
            "Rivet Notes",
            "rivet-notes",
            "rivet-notes",
            "rivet-notes-v",
            "Markdown notes in plain folders, with links, tags and todos",
            Kind::App,
            icons!("rivet-notes", "rivet-notes"),
        ),
        entry(
            "edit",
            "Rivet Edit",
            "rivet-edit",
            "rivet-edit",
            "rivet-edit-v",
            "A code editor with a file tree, quick open and syntax colors",
            Kind::App,
            icons!("rivet-edit", "rivet-edit"),
        ),
        entry(
            "terminal",
            "Rivet Terminal",
            "rivet-terminal",
            "rivet-terminal",
            "rivet-terminal-v",
            "A terminal with tabs and split panes, in your desktop's colors",
            Kind::App,
            icons!("rivet-terminal", "rivet-terminal"),
        ),
        entry(
            "ftp",
            "Rivet FTP",
            "rivet-ftp",
            "rivet-ftp",
            "rivet-ftp-v",
            "Copy files to and from servers over SFTP, side by side",
            Kind::App,
            icons!("rivet-ftp", "rivet-ftp"),
        ),
        entry(
            "snip",
            "Rivet Snip",
            "rivet-snip",
            "rivet-snip",
            "rivet-snip-v",
            "Clip and mark up screenshots",
            Kind::App,
            icons!("rivet-snip", "rivet-snip"),
        ),
        entry(
            "color",
            "Rivet Color",
            "rivet-color",
            "rivet-color",
            "rivet-color-v",
            "Pick colors from the screen and keep them in palettes",
            Kind::App,
            icons!("rivet-color", "rivet-color"),
        ),
        entry(
            "vice",
            "Rivet Vice",
            "rivet-vice",
            "rivet-vice",
            "rivet-vice-v",
            "Open archives, extract from them and make new ones",
            Kind::App,
            icons!("rivet-vice", "rivet-vice"),
        ),
        entry(
            "cinema",
            "Rivet Cinema",
            "rivet-cinema",
            "rivet-cinema",
            "rivet-cinema-v",
            "Play videos and music from files and folders",
            Kind::App,
            icons!("rivet-cinema", "rivet-cinema"),
        ),
        entry(
            "calendar",
            "Rivet Calendar",
            "rivet-calendar",
            "rivet-calendar",
            "rivet-calendar-v",
            "Your events by day, week or month, from plain folders or online accounts",
            Kind::App,
            icons!("rivet-calendar", "rivet-calendar"),
        ),
        entry(
            "longshot",
            "Rivet Long Shot",
            "rivet-longshot",
            "rivet-longshot",
            "rivet-longshot-v",
            "Look through the pictures in a folder",
            Kind::App,
            icons!("rivet-longshot", "rivet-longshot"),
        ),
        entry(
            "reader",
            "Rivet Reader",
            "rivet-reader",
            "rivet-reader",
            "rivet-reader-v",
            "Read PDFs and comic books, scrolling or a page at a time",
            Kind::App,
            icons!("rivet-reader", "rivet-reader"),
        ),
        // A login screen is installed for everyone, as root, and greetd's settings changed, so it
        // isn't an install like the others: its download's install.sh does it.
        Entry {
            system: true,
            ..entry(
                "greeter",
                "Rivet Greeter",
                "rivet-greeter",
                "rivet-greeter",
                "rivet-greeter-v",
                "A login screen in the wallpaper and colors you chose last",
                Kind::Command,
                icons!("rivet-greeter", "rivet-greeter"),
            )
        },
        Entry {
            held: true,
            ..entry(
                "mail",
                "Rivet Mail",
                "rivet-mail",
                "rivet-mail",
                "rivet-mail-v",
                "Read and send mail from your accounts, as conversations",
                Kind::App,
                icons!("rivet-mail", "rivet-mail"),
            )
        },
        Entry {
            held: true,
            ..entry(
                "contacts",
                "Rivet Contacts",
                "rivet-contacts",
                "rivet-contacts",
                "rivet-contacts-v",
                "People you write to and meet, in address books on this computer",
                Kind::App,
                icons!("rivet-contacts", "rivet-contacts"),
            )
        },
        Entry {
            held: true,
            ..entry(
                "bookmarks",
                "Rivet Bookmarks",
                "rivet-bookmarks",
                "rivet-bookmarks",
                "rivet-bookmarks-v",
                "Keep your bookmarks in groups, with a start page for your browser",
                Kind::App,
                icons!("rivet-bookmarks", "rivet-bookmarks"),
            )
        },
        Entry {
            held: true,
            ..entry(
                "riveting",
                "Riveting",
                "riveting",
                "riveting",
                "riveting-v",
                "Chat with your Rivets, alone or in rooms, and see the tasks they are doing",
                Kind::App,
                icons!("riveting", "riveting"),
            )
        },
        Entry {
            held: true,
            ..entry(
                "recap",
                "Rivet Recap",
                "rivet-recap",
                "rivet-recap",
                "rivet-recap-v",
                "Record meetings on this computer and keep notes as they happen",
                Kind::App,
                icons!("rivet-recap", "rivet-recap"),
            )
        },
        Entry {
            held: true,
            ..entry(
                "calc",
                "Rivet Calc",
                "rivet-calc",
                "rivet-calc",
                "rivet-calc-v",
                "A calculator with scientific and programmer modes and a history",
                Kind::App,
                icons!("rivet-calc", "rivet-calc"),
            )
        },
        entry(
            "fetch",
            "Rivet Fetch",
            "rivetfetch",
            "rivet-fetch",
            "rivet-fetch-v",
            "This computer at a glance in the terminal, beside Rivet the mascot",
            Kind::Command,
            icons!("rivet-fetch", "rivet-fetch"),
        ),
        // The terminal's Rivet Manager: installs and updates the apps, and serves them over MCP.
        entry(
            "rivetctl",
            "rivetctl",
            "rivetctl",
            "rivetctl",
            "rivetctl-v",
            "Install, update and build the Rivet apps from the terminal",
            Kind::Command,
            icons!("rivetctl", "rivetctl"),
        ),
        // The rivet command, for making Rivet apps. Its program has Rivet Files' old name, so a
        // `rivet` that says it's Rivet Files is never taken for it (local::detect).
        entry(
            "cli",
            "Rivet CLI",
            "rivet",
            "rivet-cli",
            "rivet-cli-v",
            "The rivet command: make, run, check, picture, bundle and release Rivet apps.",
            Kind::Command,
            icons!("rivet-cli", "rivet-cli"),
        ),
        entry(
            "shell",
            "Rivet Shell",
            "rivet-shell",
            "rivet-shell",
            "rivet-shell-v",
            "A panel, dock, launcher, widgets and wallpaper for Wayland desktops",
            Kind::Shell,
            icons!("rivet-shell", "rivet-shell"),
        ),
        // A download with no installer to run: the program goes in ~/.local/bin and the login
        // screen lists it (see `session`). Its tags keep the softcore-v names it had before it
        // moved into this repository.
        Entry {
            linux_only: true,
            ..entry(
                "softcore",
                "Softcore",
                "softcore",
                "softcore",
                "softcore-v",
                "A scrolling compositor: windows in columns on a strip you scroll through",
                Kind::Compositor,
                icons!("softcore", "softcore"),
            )
        },
        // Rivet Welcome before it was renamed. Its releases from then are rivet-welcome-vX.Y.Z, and each
        // Rivet Manager release has one of those too, for a Rivet Welcome to update itself into
        // Rivet Manager (docs/releasing.md).
        Entry {
            was: Some("rivet-welcome"),
            ..entry(
                "manager",
                "Rivet Manager",
                "rivet-manager",
                "rivet-manager",
                "rivet-manager-v",
                "Install and update the Rivet apps, with a tray icon for what's new",
                Kind::Manager,
                icons!("rivet-manager", "rivet-manager"),
            )
        },
    ]
}

/// This release's version, when it's one of this entry's.
pub fn tag_version(prefix: &str, tag: &str) -> Option<Version> {
    let rest = tag.strip_prefix(prefix)?;
    // `v` (Rivet Files) mustn't take `rivet-notes-v…`: the rest has to start with a digit.
    rest.starts_with(|c: char| c.is_ascii_digit())
        .then(|| Version::parse(rest))
        .flatten()
}

/// The computer's architecture as release archives name it (`uname -m`).
pub fn arch() -> &'static str {
    std::env::consts::ARCH
}

/// The computer's system as release archives name it (`linux`, `freebsd`).
pub fn os() -> &'static str {
    std::env::consts::OS
}

/// Whether releases carry builds for this system at all. Only Linux ones are made, so elsewhere
/// an app is built from source (`rivetctl build`).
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
        .filter(|(r, _)| archive(e, r).is_some())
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
        if stem.is_empty() || out.iter().any(|e| e.tag_prefix == prefix || e.was == Some(stem)) {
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
        let e = Entry {
            id: stem.into(),
            title,
            bin: stem.into(),
            dist: stem.into(),
            tag_prefix: prefix.into(),
            blurb: "New in the Rivet apps.".into(),
            kind: Kind::App,
            open_args: Vec::new(),
            icon: None,
            icon_modern: None,
            held: false,
            edge_while_held: false,
            system: false,
            was: None,
            bin_was: None,
            linux_only: false,
        };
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
}
