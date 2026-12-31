//! Each app with what's installed and what's released: what the window lists and what the tray
//! counts.

use crate::catalog::{self, Entry, Kind};
use crate::channel::Channel;
use crate::local::{self, Installed, Packaged, Running};
use crate::releases::{Release, Version};

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub entry: Entry,
    pub installed: Option<Installed>,
    /// The newest release that can be installed here.
    pub latest: Option<(Release, Version)>,
    /// The channel it follows: its per-app channel, or the one for every app.
    pub channel: Channel,
    /// It has a per-app channel (`rivetctl channel`).
    pub own_channel: bool,
    /// A compositor: whether the login screen lists it.
    pub session: Option<crate::session::Status>,
    /// Kept at this version (`pin`): its update is shown but never counted or installed.
    pub pinned: Option<Version>,
    /// An install or update of it was cut off before it was over (the window closed by force,
    /// the power went): the version that was going in. What's here may be half of it, so it's
    /// offered again whatever version the program says it is.
    pub interrupted: Option<Version>,
    /// The app from the system's packages (dnf, apt, pacman), beside Rivet Manager's own copy or
    /// as the only one.
    pub packaged: Option<Packaged>,
}

impl Row {
    /// The release to update to, when there's a newer one, it's ours to update and the app
    /// isn't kept at its version. An app whose install was cut off goes in again, at the version
    /// it's kept at when it's kept.
    pub fn update(&self) -> Option<&(Release, Version)> {
        self.available().filter(|l| self.pinned.as_ref().is_none_or(|p| self.interrupted.is_some() && *p == l.1))
    }

    /// The update there is, whether or not the app is kept at its version: what "kept at 0.6.0,
    /// 0.7.0 is out" names. An edge build is replaced by any other edge build (they're told apart
    /// by commit), and by the channel's release once the channel isn't Edge any more, even
    /// though that's older. A version that was withdrawn is replaced by the newest good one the
    /// channel has, which is older when the fix went out on another channel.
    pub fn available(&self) -> Option<&(Release, Version)> {
        if self.package_covers() {
            return None;
        }
        let i = self.installed.as_ref()?;
        let l = self.latest.as_ref()?;
        // Cut off halfway: what the channel has goes in again, whatever the program says it is.
        if self.interrupted.is_some() && i.ours {
            return Some(l);
        }
        let have_edge = i.version.as_ref().is_some_and(|v| v.edge().is_some());
        let newer = match &i.version {
            None => true,
            Some(v) if l.1.edge().is_some() => *v < l.1 || (have_edge && *v != l.1),
            Some(v) => have_edge || *v < l.1 || (*v != l.1 && self.entry.yanked.contains(v)),
        };
        (i.ours && newer).then_some(l)
    }

    /// The installed version, when it was withdrawn (`yanked`) and it's ours to replace.
    pub fn withdrawn(&self) -> Option<&Version> {
        if self.package_covers() {
            return None;
        }
        let i = self.installed.as_ref()?;
        i.version.as_ref().filter(|v| i.ours && self.entry.yanked.contains(v))
    }

    /// The update goes back from a withdrawn version to an older one.
    pub fn goes_back(&self) -> bool {
        self.withdrawn().is_some_and(|v| self.update().is_some_and(|l| l.1 < *v))
    }

    /// "0.5.0 was withdrawn because of a problem", for an app that has a withdrawn version.
    pub fn withdrawn_note(&self) -> Option<String> {
        self.withdrawn().map(|v| rivet_i18n::t!("withdrawn", version = v.to_string()))
    }

    /// A newer release of an app installed some other way (a package, Flatpak), whose update is
    /// left to where it came from: there to say so, never to install.
    pub fn newer_elsewhere(&self) -> Option<&(Release, Version)> {
        let i = self.installed.as_ref()?;
        let l = self.latest.as_ref()?;
        let v = i.version.as_ref()?;
        let newer = l.1.edge().is_none() && v.edge().is_none() && *v < l.1;
        (!i.ours && i.running == Running::No && newer).then_some(l)
    }

    /// The update goes back from an edge build to a release.
    pub fn leaves_edge(&self) -> bool {
        self.update().is_some_and(|l| l.1.edge().is_none())
            && self
                .installed
                .as_ref()
                .and_then(|i| i.version.as_ref())
                .is_some_and(|v| v.edge().is_some())
    }

    /// Can be installed (released, and not here yet).
    pub fn installable(&self) -> Option<&(Release, Version)> {
        if self.installed.is_some() {
            None
        } else {
            self.latest.as_ref()
        }
    }

    /// Rivet Manager running without being installed: the release that would install it. Or,
    /// for an app from the system's packages, a newer release on a channel the package doesn't
    /// follow (alpha, edge), installed in front of it for this person only.
    pub fn install_copy(&self) -> Option<&(Release, Version)> {
        let i = self.installed.as_ref()?;
        if let Some(p) = &self.packaged
            && i.running == Running::No
        {
            let l = self.latest.as_ref()?;
            let newer = match &p.version {
                Some(v) => l.1.edge().is_some() || *v < l.1,
                None => true,
            };
            return (!i.ours && !self.package_covers() && newer).then_some(l);
        }
        (i.running != Running::No)
            .then_some(self.latest.as_ref())
            .flatten()
    }

    /// The system's packages have the app, and it follows Stable, which they carry: its updates
    /// come with the system's, and Rivet Manager steps aside. On Alpha or Edge it doesn't.
    pub fn package_covers(&self) -> bool {
        self.packaged.is_some() && self.channel == Channel::Stable
    }

    /// Rivet Manager's own copy is in front of the system package's on PATH, on a channel the
    /// package covers: it isn't updated any more, and removing it puts the package's in use.
    pub fn shadows_package(&self) -> bool {
        self.package_covers() && self.installed.as_ref().is_some_and(|i| i.ours)
    }

    /// What this program needs before it can install or update the app: "Needs Rivet Manager
    /// 0.13.0 or newer".
    pub fn needs_client(&self) -> Option<String> {
        self.entry.needs_client.as_ref().map(|v| rivet_i18n::t!("needs-client", program = crate::host().title, version = v.to_string()))
    }

    pub fn is_manager(&self) -> bool {
        self.entry.kind == Kind::Manager
    }

    /// "Installing Rivet Notes 0.7.1 didn't finish. Install it again to fix it.", for an app
    /// whose install was cut off.
    pub fn interrupted_note(&self) -> Option<String> {
        self.interrupted.as_ref().map(|v| rivet_i18n::t!("interrupted-note", app = self.entry.title.as_str(), version = v.to_string()))
    }
}

/// Every app, with what's installed (each program is asked its version, side by side), and what
/// its channel offers: its per-app channel, else `channel` (the setting). A held app whose edge
/// builds go out is listed to people on the Edge channel. One installed here before it was held
/// stays, with nothing offered, so it can still be removed.
pub fn rows(releases: &[Release], channel: Channel) -> Vec<Row> {
    rows_of(releases, channel, false)
}

/// The same, held apps included (`rivetctl --held`).
pub fn rows_held(releases: &[Release], channel: Channel) -> Vec<Row> {
    rows_of(releases, channel, true)
}

fn rows_of(releases: &[Release], channel: Channel, held: bool) -> Vec<Row> {
    let own = crate::channel::own();
    let pins = crate::pin::all();
    // With each, whether it's offered; one that isn't is looked for all the same.
    let entries: Vec<(Entry, bool)> = catalog::discovered(releases, true)
        .into_iter()
        .filter_map(|e| {
            let c = own.get(&e.id).copied().unwrap_or(channel);
            let offered = listed(&e, c, held);
            (offered || listed(&e, c, true)).then_some((e, offered))
        })
        .collect();
    let found: Vec<(Option<Installed>, Option<Packaged>)> = std::thread::scope(|s| {
        let hs: Vec<_> = entries
            .iter()
            .map(|(e, _)| {
                s.spawn(move || {
                    let installed = local::detect(e);
                    // Only an app that's here can be in the system's packages.
                    let packaged = installed.as_ref().and_then(|_| local::packaged(e));
                    (installed, packaged)
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap_or((None, None))).collect()
    });
    entries
        .into_iter()
        .zip(found)
        .filter(|((_, offered), (installed, _))| *offered || installed.as_ref().is_some_and(|i| i.ours))
        .map(|((entry, offered), (installed, packaged))| {
            let mine = own.get(&entry.id).copied();
            let channel = mine.unwrap_or(channel);
            // An app that needs a newer Rivet Manager or rivetctl is listed with nothing to install.
            let latest = catalog::latest(&entry, releases, channel).filter(|_| offered && entry.needs_client.is_none()).map(|(r, v)| (r.clone(), v));
            let pinned = installed.as_ref().and(pins.get(&entry.id).cloned());
            // Checks pretend what's installed, so nothing of theirs was cut off. A backup from
            // before backups said what they were for names what would go in now.
            let interrupted = if local::pretending() { None } else { crate::install::interrupted(&entry).and_then(|to| to.or_else(|| latest.as_ref().map(|l| l.1.clone()))) };
            Row {
                session: (entry.kind == Kind::Compositor && crate::session::supported()).then(crate::session::status),
                entry,
                installed,
                latest,
                channel,
                own_channel: mine.is_some(),
                pinned,
                interrupted,
                packaged,
            }
        })
        .collect()
}

/// Whether an app following `channel` is listed: a held one only when the held apps are asked
/// for, or when it follows Edge and its edge builds go out; one installed for everyone, or one
/// that doesn't build on this system (Softcore off Linux), never.
fn listed(e: &Entry, channel: Channel, held: bool) -> bool {
    listed_on(e, channel, held, crate::catalog::os())
}

fn listed_on(e: &Entry, channel: Channel, held: bool, os: &str) -> bool {
    !e.system && e.runs_on(os) && (held || !e.held || (e.edge_while_held && channel == Channel::Edge))
}

/// The ones with updates.
pub fn updates(rows: &[Row]) -> Vec<&Row> {
    rows.iter().filter(|r| r.update().is_some()).collect()
}

/// "Rivet Files 0.7.0", for each update.
pub fn update_names(rows: &[Row]) -> Vec<String> {
    updates(rows)
        .iter()
        .filter_map(|r| Some(format!("{} {}", r.entry.title, r.update()?.1.short())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::releases::parse;

    fn row(id: &str, installed: Option<(&str, bool)>) -> Row {
        let list = parse(include_str!(
            "../../../apps/rivet-manager/data/demo-releases.json"
        ))
        .unwrap();
        let entry = catalog::known().into_iter().find(|e| e.id == id).unwrap();
        let latest = catalog::latest(&entry, &list, Channel::Stable).map(|(r, v)| (r.clone(), v));
        let installed = installed.map(|(v, ours)| Installed {
            path: "/x".into(),
            version: Version::parse(v),
            ours,
            running: Running::No,
        });
        Row {
            entry,
            installed,
            latest,
            channel: Channel::Stable,
            own_channel: false,
            session: None,
            pinned: None,
            interrupted: None,
            packaged: None,
        }
    }

    fn packaged(version: &str) -> Option<Packaged> {
        Some(Packaged { path: "/usr/bin/x".into(), version: Version::parse(version), owner: local::Owner { tool: "rpm", package: "x".into() } })
    }

    #[test]
    fn the_systems_package_comes_first_on_stable() {
        // Rivet Manager's copy in front of the package's, on Stable: never updated, and named
        // so it can be removed.
        let mut both = row("files", Some(("0.14.0", true)));
        both.packaged = packaged("0.14.0");
        assert!(both.update().is_none() && both.available().is_none() && both.shadows_package());
        // The package's alone: left to the system, as any package is.
        let mut alone = row("files", Some(("0.14.0", false)));
        alone.packaged = packaged("0.14.0");
        assert!(alone.update().is_none() && alone.install_copy().is_none() && !alone.shadows_package());
        assert!(alone.newer_elsewhere().is_some());
        // On Alpha or Edge, which the package doesn't carry, a newer release goes in front of it.
        alone.channel = Channel::Edge;
        assert!(alone.install_copy().is_some() && alone.update().is_none() && !alone.package_covers());
        alone.packaged = packaged("99.0.0");
        assert!(alone.install_copy().is_none(), "nothing newer than the package's");
        // Once installed, Rivet Manager's copy on Edge updates as any other.
        both.channel = Channel::Edge;
        assert!(!both.shadows_package() && both.update().is_some());
        // Without the system's packages, nothing changes.
        assert!(row("files", Some(("0.14.0", true))).update().is_some());
        assert!(row("files", Some(("0.14.0", false))).install_copy().is_none());
    }

    #[test]
    fn what_needs_updating() {
        assert!(row("files", Some(("0.14.0", true))).update().is_some());
        assert!(row("files", Some(("0.14.1", true))).update().is_none());
        // Newer than released (a build from source): nothing to do.
        assert!(row("files", Some(("0.15.0", true))).update().is_none());
        // From a package: left to the package manager, but named.
        assert!(row("files", Some(("0.14.0", false))).update().is_none());
        assert!(row("files", Some(("0.14.0", false))).newer_elsewhere().is_some());
        assert!(row("files", Some(("0.14.1", false))).newer_elsewhere().is_none());
        assert!(row("files", Some(("0.14.0", true))).newer_elsewhere().is_none());
        assert!(row("files", None).installable().is_some());
        let mut unreleased = row("shell", None);
        unreleased.latest = None;
        assert!(unreleased.installable().is_none());
        // Rivet Manager from an AppImage: here already, so no Install and no update to count,
        // though a copy can still be installed when asked for.
        let mut w = row("manager", Some(("0.0.1", false)));
        w.installed.as_mut().unwrap().running = Running::AppImage;
        assert!(w.installable().is_none() && w.update().is_none());
        assert!(w.install_copy().is_some());
        assert!(
            row("files", Some(("0.14.0", false)))
                .install_copy()
                .is_none()
        );
        let rows = [
            row("files", Some(("0.14.0", true))),
            row("notes", Some(("0.7.0", true))),
            row("edit", Some(("0.5.0", true))),
        ];
        assert_eq!(
            update_names(&rows),
            ["Rivet Files 0.14.1", "Rivet Notes 0.7.1"]
        );
    }

    /// A withdrawn version is left for the newest good one the channel has: the fix when it's
    /// there, else the version before, which nothing offered until now.
    #[test]
    fn a_withdrawn_version_goes_to_the_newest_good_one() {
        let on = |have: &str, yanked: &[&str]| {
            let mut r = row("files", Some((have, true)));
            r.entry.yanked = yanked.iter().filter_map(|v| Version::parse(v)).collect();
            r
        };
        // The demo list's newest Rivet Files is 0.14.1.
        let ahead = on("0.14.2", &["0.14.2"]);
        assert_eq!(ahead.update().map(|l| l.1.to_string()).as_deref(), Some("0.14.1"));
        assert!(ahead.goes_back() && !ahead.leaves_edge());
        assert_eq!(ahead.withdrawn_note().as_deref(), Some("0.14.2 was withdrawn because of a problem"));
        assert_eq!(update_names(std::slice::from_ref(&ahead)), ["Rivet Files 0.14.1"]);
        // Newer than released and not withdrawn (a build from source): left alone, as before.
        assert!(on("0.14.2", &[]).update().is_none() && on("0.14.2", &["0.14.0"]).withdrawn().is_none());
        // The fix is out on this channel: an update like any other.
        let behind = on("0.14.0", &["0.14.0"]);
        assert!(behind.update().is_some() && !behind.goes_back() && behind.withdrawn().is_some());
        // Kept there, it waits; from a package, it's the package's to replace.
        let mut kept = ahead.clone();
        kept.pinned = Version::parse("0.14.2");
        assert!(kept.update().is_none() && kept.available().is_some() && !kept.goes_back());
        let mut packaged = ahead;
        packaged.installed.as_mut().unwrap().ours = false;
        assert!(packaged.update().is_none() && packaged.withdrawn().is_none() && packaged.withdrawn_note().is_none());
    }

    #[test]
    fn edge_builds_update_by_commit_and_go_back_to_releases() {
        let with = |have: &str, offered: &str| {
            let mut r = row("notes", Some((have, true)));
            r.latest.as_mut().unwrap().1 = Version::parse(offered).unwrap();
            r
        };
        let (e1, e2) = (
            "0.2.1-edge.20261126.g1111111",
            "0.2.1-edge.20261127.g2222222",
        );
        // Edge: from a release to the edge build, and from one commit to another.
        assert!(with("0.2.0", e1).update().is_some());
        assert!(with(e1, e2).update().is_some());
        assert!(with(e2, e1).update().is_some());
        assert!(with(e2, e2).update().is_none());
        // A build from source newer than the edge build is left alone.
        assert!(with("0.3.0", e1).update().is_none());
        // Back to Stable: the release replaces the edge build, though its number is lower.
        let back = with(e2, "0.2.0");
        assert!(back.update().is_some() && back.leaves_edge());
        assert!(!with("0.1.0", "0.2.0").leaves_edge());
    }

    #[test]
    fn kept_apps_show_their_update_but_never_count_it() {
        let keep = |id: &str, have: &str| {
            let mut r = row(id, Some((have, true)));
            r.pinned = Version::parse(have);
            r
        };
        let files = keep("files", "0.14.0");
        assert!(files.update().is_none());
        assert_eq!(
            files.available().map(|l| l.1.to_string()).as_deref(),
            Some("0.14.1")
        );
        // Update All, the tray's count and its notification all go by these.
        let rows = [
            files,
            keep("notes", "0.7.0"),
            row("edit", Some(("0.5.0", true))),
            row("terminal", Some(("0.0.1", true))),
        ];
        assert!(updates(&rows).iter().all(|r| r.pinned.is_none()));
        assert_eq!(update_names(&rows).len(), updates(&rows).len());
        assert!(
            !update_names(&rows)
                .iter()
                .any(|n| n.starts_with("Rivet Files") || n.starts_with("Rivet Notes"))
        );
        // Let go again, it updates as before.
        let mut free = keep("files", "0.14.0");
        free.pinned = None;
        assert!(free.update().is_some());
        // Kept on an edge build: the next edge build and the way back to a release both wait.
        let mut e = keep("notes", "0.2.1-edge.20261126.g1111111");
        e.latest.as_mut().unwrap().1 = Version::parse("0.2.1-edge.20261127.g2222222").unwrap();
        assert!(e.update().is_none() && e.available().is_some() && !e.leaves_edge());
    }

    /// An app whose install was cut off is offered again though its program says it's the
    /// newest, so Update All, the tray and rivetctl update put it right.
    #[test]
    fn an_app_cut_off_halfway_goes_in_again() {
        let cut = |have: &str| {
            let mut r = row("files", Some((have, true)));
            r.interrupted = Version::parse("0.14.1");
            r
        };
        assert!(row("files", Some(("0.14.1", true))).update().is_none());
        let again = cut("0.14.1");
        assert_eq!(again.update().map(|l| l.1.to_string()).as_deref(), Some("0.14.1"));
        assert_eq!(update_names(std::slice::from_ref(&again)), ["Rivet Files 0.14.1"]);
        assert_eq!(again.interrupted_note().as_deref(), Some("Installing Rivet Files 0.14.1 didn't finish. Install it again to fix it."));
        // A build from source newer than the release, cut off: the release goes in.
        assert!(cut("0.15.0").update().is_some());
        // Kept at the version that was going in, it goes in again; kept at another, it waits.
        let mut kept = cut("0.14.1");
        kept.pinned = Version::parse("0.14.1");
        assert!(kept.update().is_some());
        kept.pinned = Version::parse("0.14.0");
        assert!(kept.update().is_none() && kept.available().is_some());
        // From a package: never ours to install over.
        let mut packaged = cut("0.14.1");
        packaged.installed.as_mut().unwrap().ours = false;
        assert!(packaged.update().is_none());
        assert!(row("files", Some(("0.14.1", true))).interrupted_note().is_none());
    }

    #[test]
    fn held_apps_with_edge_builds_show_on_the_edge_channel_only() {
        let ids = |c: Channel| {
            catalog::known()
                .into_iter()
                .filter(|e| listed(e, c, false))
                .map(|e| e.id)
                .collect::<Vec<_>>()
        };
        let edge = ids(Channel::Edge);
        for id in catalog::known().into_iter().filter(|e| e.edge_while_held).map(|e| e.id) {
            assert!(edge.contains(&id), "{id} on edge");
            assert!(!ids(Channel::Stable).contains(&id), "{id} on stable");
            assert!(!ids(Channel::Pre).contains(&id), "{id} on alpha");
        }
        // No app is on edge while held now. One that is shows on Edge only, as Rivet Cinema did
        // until its first release.
        let mut cinema = catalog::known().into_iter().find(|e| e.id == "cinema").unwrap();
        (cinema.held, cinema.edge_while_held) = (true, true);
        assert!(listed(&cinema, Channel::Edge, false));
        assert!(!listed(&cinema, Channel::Stable, false) && !listed(&cinema, Channel::Pre, false));
        assert!(
            !edge
                .iter()
                .any(|i| ["mail"].contains(&i.as_str()))
        );        // Released now: on every channel.
        for c in [Channel::Stable, Channel::Pre, Channel::Edge] {
            for id in ["rivetctl", "reader", "longshot", "cinema"] {
                assert!(ids(c).contains(&id.to_string()), "{id} on {c:?}");
            }
            // Installed for everyone by its own install.sh: never offered, held apps or not.
            assert!(!ids(c).contains(&"greeter".to_string()), "greeter on {c:?}");
            assert!(!ids(c).contains(&"lockbox".to_string()), "lockbox on {c:?}");
        }
        assert!(
            !catalog::discovered(&[], true)
                .iter()
                .any(|e| e.id == "greeter")
        );
    }

    /// Rivet Mail went in before it was held: still listed, to remove, and never offered a
    /// release of it that turns up. The held apps that aren't installed stay out.
    #[test]
    fn an_installed_app_held_since_stays_listed() {
        if !crate::in_its_own_process("state::tests::an_installed_app_held_since_stays_listed", &[("RIVET_WELCOME_INSTALLED", "mail=0.1.0".as_ref())]) {
            return;
        }
        let mail = catalog::known().into_iter().find(|e| e.id == "mail").unwrap();
        assert!(mail.held && !mail.edge_while_held);
        let name = format!("{}-0.2.0-{}-linux.tar.gz", mail.dist, catalog::arch());
        let list = vec![Release {
            tag: format!("{}0.2.0", mail.tag_prefix),
            name: "Rivet Mail 0.2.0".into(),
            prerelease: false,
            published: "2026-12-26T00:00:00Z".into(),
            url: String::new(),
            notes: String::new(),
            assets: vec![crate::releases::Asset { url: format!("https://example.com/{name}"), name, size: 10 }],
        }];
        let held = |rows: &[Row]| rows.iter().filter(|r| r.entry.held).map(|r| r.entry.id.clone()).collect::<Vec<_>>();
        let listed = rows(&list, Channel::Stable);
        assert_eq!(held(&listed), ["mail"]);
        let row = listed.iter().find(|r| r.entry.id == "mail").unwrap();
        assert!(row.installed.as_ref().is_some_and(|i| i.ours));
        assert!(row.latest.is_none() && row.update().is_none());
        // Asked for with the held apps, it's offered what there is, as before.
        let all = rows_held(&list, Channel::Stable);
        assert!(held(&all).len() > 1);
        assert!(all.iter().find(|r| r.entry.id == "mail").unwrap().update().is_some());
    }

    #[test]
    fn apps_are_listed_on_the_systems_they_run_on() {
        let softcore = catalog::known().into_iter().find(|e| e.id == "softcore").unwrap();
        assert!(listed_on(&softcore, Channel::Stable, false, "linux"));
        assert!(listed_on(&softcore, Channel::Stable, false, "freebsd"));
        let linux_only = catalog::Entry { os: vec!["linux".into()], ..softcore };
        assert!(!listed_on(&linux_only, Channel::Stable, true, "freebsd"));
        let notes = catalog::known().into_iter().find(|e| e.id == "notes").unwrap();
        assert!(listed_on(&notes, Channel::Stable, false, "freebsd"));
    }
}
