//! The engine against stand-in programs: shell scripts named pacman, pacman-conf, curl, flatpak,
//! pkcon and pkg in a folder of their own, and a folder read as the system. Nothing here runs a
//! real package manager or asks for a password.

use super::*;
use std::os::unix::fs::PermissionsExt;

struct Fake {
    dir: PathBuf,
    env: Env,
}

impl Fake {
    fn new(name: &str, os_release: &str) -> Fake {
        let dir = std::env::temp_dir().join(format!("rivet-system-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["root/etc", "root/var/lib/pacman/local", "root/proc/sys/kernel", "bin", "cache", "mirror"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        std::fs::write(dir.join("root/etc/os-release"), os_release).unwrap();
        let env = Env { root: dir.join("root"), programs: Some(dir.join("bin")), cache: dir.join("cache"), desktop: String::new() };
        Fake { dir, env }
    }

    /// A stand-in program: a shell script.
    fn program(&self, name: &str, script: &str) {
        let p = self.dir.join("bin").join(name);
        std::fs::write(&p, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// What the stand-ins were run with, a line each.
    fn ran(&self) -> Vec<String> {
        std::fs::read_to_string(self.dir.join("ran")).unwrap_or_default().lines().map(String::from).collect()
    }

    /// Rivet Mixtape as installed: CachyOS with [rivet] and rivet-desktop, and a pacman with
    /// three updates, one of them the kernel.
    fn mixtape(name: &str) -> Fake {
        let f = Fake::new(name, "NAME=\"CachyOS Linux\"\nPRETTY_NAME=\"CachyOS\"\nID=cachyos\nID_LIKE=arch\n");
        std::fs::write(f.dir.join("root/etc/pacman.conf"), "[options]\nHoldPkg = pacman glibc\n\n[cachyos]\nInclude = /etc/pacman.d/cachyos-mirrorlist\n\n[rivet]\nSigLevel = Required DatabaseRequired\nServer = https://example.invalid/arch\n").unwrap();
        std::fs::create_dir_all(f.dir.join("root/var/lib/pacman/local/rivet-desktop-0.4.0-1")).unwrap();
        let ran = f.dir.join("ran");
        let mirror = f.dir.join("mirror");
        for repo in ["cachyos", "extra", "rivet"] {
            std::fs::write(mirror.join(format!("{repo}.db")), "list").unwrap();
        }
        std::fs::write(mirror.join("rivet.db.sig"), "sig").unwrap();
        f.program("pacman-conf", &format!("case \"$*\" in\n  --repo-list) printf 'cachyos\\nextra\\nrivet\\n';;\n  --repo=*) echo 'file://{}';;\n  DBPath) echo /var/lib/pacman/;;\nesac", mirror.display()));
        // curl: the last argument is file://PATH, -o names where it goes.
        f.program("curl", "while [ $# -gt 1 ]; do if [ \"$1\" = -o ]; then out=$2; fi; shift; done\nsrc=${1#file://}\n[ -f \"$src\" ] || exit 22\ncp \"$src\" \"$out\"");
        f.program(
            "pacman",
            &format!(
                "echo \"pacman $*\" >> '{ran}'\ncase \"$*\" in\n  *-Qu*) printf 'linux-cachyos 6.18.2-2 -> 6.18.3-1\\nrivet-shell 0.12.0-1 -> 0.13.0-1\\nmesa 1:26.2.4-1 -> 1:26.2.5-1\\nheld 1-1 -> 2-1 [ignored]\\n';;\n  *-Sup*) printf 'linux-cachyos\\t6.18.3-1\\t1000\\tcachyos-v3\\nrivet-shell\\t0.13.0-1\\t200\\trivet\\nmesa\\t1:26.2.5-1\\t30\\textra\\nlibnew\\t1.0-1\\t4\\textra\\n';;\n  *-Syu*) echo ':: Synchronizing package databases...'; echo 'upgrading mesa...';;\nesac",
                ran = ran.display()
            ),
        );
        f
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn mixtape_is_cachyos_with_rivets_repository_and_desktop() {
    let f = Fake::mixtape("detect");
    let p = platform(&f.env);
    assert_eq!((p.system, p.backend, p.ours()), (System::Mixtape, Some(Backend::Pacman), true));
    assert_eq!(p.name, "CachyOS");

    // Its live session is left alone: nothing there to update through.
    let live = Fake::mixtape("live");
    std::fs::create_dir_all(live.dir.join("root/run/archiso")).unwrap();
    let p = platform(&live.env);
    assert_eq!((p.system, p.backend, p.ours()), (System::Live, None, false));

    // CachyOS without the Rivet desktop is someone else's system: nothing to update through.
    std::fs::remove_dir_all(f.dir.join("root/var/lib/pacman/local/rivet-desktop-0.4.0-1")).unwrap();
    std::fs::create_dir_all(f.dir.join("root/var/lib/pacman/local/not-rivet-desktop-1-1")).unwrap();
    let p = platform(&f.env);
    assert_eq!((p.system, p.backend, p.ours()), (System::Arch, None, false));
}

#[test]
fn other_systems_name_their_updater_and_update_through_packagekit_only() {
    let f = Fake::new("fedora", "NAME=\"Fedora Linux\"\nPRETTY_NAME=\"Fedora Linux 44 (Workstation Edition)\"\nID=fedora\n");
    f.program("gnome-software", "true");
    f.program("plasma-discover", "true");
    let p = platform(&f.env);
    assert_eq!((p.system, p.backend, p.ours()), (System::Linux, None, false));
    assert_eq!(p.other.as_ref().map(|u| u.name), Some("GNOME Software"));
    // The desktop's own updater wins over the first one found.
    let kde = Env { desktop: "KDE".into(), ..f.env.clone() };
    assert_eq!(platform(&kde).other.map(|u| u.name), Some("Discover"));

    f.program("pkcon", "case \"$*\" in\n  backend-details) echo 'Name:\t\tdnf5';;\n  *refresh*) exit 0;;\n  *get-updates*) printf 'Transaction:\\tGetting updates\\nStatus: \\tFinished\\nResults:\\nAvailable    1password-cli-2.44.0-1.fc44.x86_64 (terra)\\nEnhancement  ImageMagick-libs-1:7.1.2.38-2.fc44.x86_64 (updates)\\nSecurity     kernel-core-7.4.3-200.fc44.x86_64 (updates)              The Linux kernel\\n';;\nesac");
    let p = platform(&f.env);
    assert_eq!(p.backend, Some(Backend::PackageKit));
    let found = check(&f.env, &p).unwrap();
    let rows: Vec<(&str, &str, &str)> = found.changes.iter().map(|c| (c.name.as_str(), c.to.as_str(), c.source.as_str())).collect();
    assert_eq!(rows, [("1password-cli", "2.44.0-1.fc44", "terra"), ("ImageMagick-libs", "1:7.1.2.38-2.fc44", "updates"), ("kernel-core", "7.4.3-200.fc44", "updates")]);
    assert_eq!(found.reboot, Some(Reboot::Kernel));
    assert_eq!(found.download(), None);

    // An Arch system gets PackageKit only when it drives pacman, and an image-based one nothing.
    let arch = Fake::new("arch", "NAME=\"Arch Linux\"\nID=arch\n");
    arch.program("pkcon", "echo 'Name:\t\talpm'");
    assert_eq!(platform(&arch.env).backend, Some(Backend::PackageKit));
    std::fs::create_dir_all(f.dir.join("root/run")).unwrap();
    std::fs::write(f.dir.join("root/run/ostree-booted"), "").unwrap();
    assert_eq!(platform(&f.env).backend, None);
}

#[test]
fn a_check_reads_downloaded_lists_and_changes_nothing() {
    let f = Fake::mixtape("check");
    f.program("flatpak", "printf 'com.spotify.Client\\tSpotify\\t1.2.77\\tstable\\t134.9\\302\\240MB\\ncom.spotify.Client\\tSpotify\\t1.2.77\\tstable\\t134.9\\302\\240MB\\norg.freedesktop.Platform.GL.default\\tMesa\\t\\t25.08\\t1.5\\302\\240kB\\n'");
    f.program("snapper", "true");
    std::fs::create_dir_all(f.dir.join("root/etc/snapper/configs")).unwrap();
    std::fs::write(f.dir.join("root/etc/snapper/configs/root"), "").unwrap();
    let p = platform(&f.env);
    assert!(p.flatpak);
    let found = check(&f.env, &p).unwrap();

    let rows: Vec<_> = found.changes.iter().map(|c| (c.name.as_str(), c.from.as_deref(), c.to.as_str(), c.source.as_str(), c.size)).collect();
    assert_eq!(
        rows,
        [
            ("linux-cachyos", Some("6.18.2-2"), "6.18.3-1", "CachyOS", Some(1000)),
            ("rivet-shell", Some("0.12.0-1"), "0.13.0-1", "Rivet", Some(200)),
            ("mesa", Some("1:26.2.4-1"), "1:26.2.5-1", "Arch", Some(30)),
            // A package the update adds has no version before.
            ("libnew", None, "1.0-1", "Arch", Some(4)),
            ("Spotify", None, "1.2.77", "Flatpak", Some(134_900_000)),
            ("Mesa", None, "25.08", "Flatpak", Some(1500)),
        ]
    );
    assert_eq!(found.download(), Some(1234 + 134_900_000 + 1500));
    assert_eq!(found.reboot, Some(Reboot::Kernel));
    assert_eq!(found.snapshots.as_deref(), Some("Snapper"));

    // The lists went to the cache folder, the signed one with its signature, and pacman read
    // them from there beside a link to what's installed.
    let db = f.dir.join("cache/pacman");
    for file in ["sync/cachyos.db", "sync/extra.db", "sync/rivet.db", "sync/rivet.db.sig"] {
        assert!(db.join(file).is_file(), "{file}");
    }
    assert!(!db.join("sync/extra.db.sig").exists());
    assert_eq!(std::fs::read_link(db.join("local")).unwrap(), f.dir.join("root/var/lib/pacman/local"));
    let ran = f.ran();
    assert!(ran.iter().all(|l| l.contains(&format!("--dbpath {}", db.display()))), "{ran:?}");
    assert!(!ran.iter().any(|l| l.contains("-Sy")), "a check never syncs the system's lists: {ran:?}");

    // The window and the tray read the same check back.
    assert_eq!(last_check(&f.env), Some(found));
}

#[test]
fn an_update_is_fixed_commands_with_the_keyring_first() {
    let f = Fake::mixtape("update");
    f.program("flatpak", &format!("echo \"flatpak $*\" >> '{}'", f.dir.join("ran").display()));
    let p = platform(&f.env);
    let change = |name: &str, source: &str| Change { name: name.into(), from: None, to: "2".into(), source: source.into(), size: None };
    let found = Check { changes: vec![change("cachyos-keyring", "CachyOS"), change("mesa", "Arch"), change("Spotify", "Flatpak")], keyrings: vec!["cachyos-keyring".into()], reboot: Some(Reboot::Core), ..Default::default() };
    // A settings file the update leaves a new version beside, and one from long ago.
    std::fs::write(f.dir.join("root/etc/old.conf.pacnew"), "").unwrap();
    let long_ago = std::fs::File::open(f.dir.join("root/etc/old.conf.pacnew")).unwrap();
    long_ago.set_modified(SystemTime::now() - std::time::Duration::from_secs(86_400)).unwrap();
    let pacman = f.dir.join("bin/pacman").display().to_string();
    f.program("pacman", &format!("echo \"pacman $*\" >> '{}'\ncase \"$*\" in *-Syu*) echo 'upgrading mesa...'; echo 'warning: /etc/pacman.conf installed as /etc/pacman.conf.pacnew' >&2; touch '{}';; esac", f.dir.join("ran").display(), f.dir.join("root/etc/pacman.conf.pacnew").display()));

    let steps = std::cell::RefCell::new(Vec::new());
    let out = update(&f.env, &p, &found, Ask::Window, &|s| steps.borrow_mut().push(s)).unwrap();
    assert_eq!(f.ran(), ["pacman -Sy --needed --noconfirm -- cachyos-keyring", "pacman -Syu --noconfirm", "flatpak update -y --noninteractive"]);
    let steps = steps.into_inner();
    let order: Vec<&Step> = steps.iter().filter(|s| !matches!(s, Step::Line(_))).collect();
    assert_eq!(order, [&Step::Keyring, &Step::Packages, &Step::Flatpak]);
    assert!(steps.contains(&Step::Line("upgrading mesa...".into())));
    assert_eq!(out.pacnew, [PathBuf::from("/etc/pacman.conf.pacnew")]);
    assert_eq!((out.updated, out.reboot, out.flatpak_error.clone()), (3, Some(Reboot::Core), None));
    assert!(std::fs::read_to_string(log_file(&f.env)).unwrap().contains("installed as /etc/pacman.conf.pacnew"));
    assert!(pacman.starts_with('/'), "the package manager is run by its whole path");

    // The running kernel's modules replaced: a restart for the kernel, whatever the names said.
    std::fs::write(f.dir.join("root/proc/sys/kernel/osrelease"), "6.18.2-2-cachyos\n").unwrap();
    std::fs::create_dir_all(f.dir.join("root/usr/lib/modules/6.18.3-1-cachyos")).unwrap();
    let out = update(&f.env, &p, &Check { changes: vec![change("mesa", "Arch")], ..Default::default() }, Ask::Window, &|_| {}).unwrap();
    assert_eq!(out.reboot, Some(Reboot::Kernel));
}

#[test]
fn a_held_lock_stops_the_update_before_it_starts() {
    let f = Fake::mixtape("lock");
    let p = platform(&f.env);
    let found = Check { changes: vec![Change { name: "mesa".into(), from: None, to: "2".into(), source: "Arch".into(), size: None }], ..Default::default() };
    assert_eq!(pacman_lock(&f.env), Lock::Free);
    std::fs::write(f.dir.join("root/var/lib/pacman/db.lck"), "").unwrap();
    // Nothing that takes the lock is running: it was left behind, and the person is told how
    // to clear it rather than having it cleared for them.
    let stale = update(&f.env, &p, &found, Ask::Window, &|_| {}).unwrap_err();
    assert_eq!(stale, Problem::Locked(Lock::Stale("/var/lib/pacman/db.lck".into())));
    assert!(stale.text().contains("sudo rm /var/lib/pacman/db.lck"));
    // pamac is at work.
    std::fs::create_dir_all(f.dir.join("root/proc/4242")).unwrap();
    std::fs::write(f.dir.join("root/proc/4242/comm"), "pamac-daemon\n").unwrap();
    assert_eq!(update(&f.env, &p, &found, Ask::Window, &|_| {}).unwrap_err(), Problem::Locked(Lock::Busy("pamac-daemon".into())));
    assert!(f.ran().iter().all(|l| !l.contains("-Syu")), "pacman never ran");
}

#[test]
fn a_failed_update_says_pacmans_last_words_and_the_command() {
    let f = Fake::mixtape("failed");
    let p = platform(&f.env);
    f.program("pacman", "echo ':: Synchronizing package databases...'; echo 'error: failed to commit transaction (conflicting files)' >&2; echo 'Errors occurred, no packages were upgraded.' >&2; exit 1");
    let found = Check { changes: vec![Change { name: "mesa".into(), from: None, to: "2".into(), source: "Arch".into(), size: None }], ..Default::default() };
    let e = update(&f.env, &p, &found, Ask::Window, &|_| {}).unwrap_err();
    assert_eq!(e, Problem::Failed("failed to commit transaction (conflicting files)".into(), "sudo pacman -Syu".into()));
}

/// With a keyring among the updates the password is asked for twice. Not giving the second
/// one leaves the keyring in and the rest undone, so it never says nothing was updated.
#[test]
fn a_password_not_given_after_the_keyring_names_the_rest() {
    assert_eq!(Problem::Declined.text(), "The password wasn't given, so nothing was updated.");
    let partway = Problem::Declined.after_keyring("sudo pacman -Syu");
    assert_eq!(partway, Problem::Partway("sudo pacman -Syu".into()));
    assert_eq!(partway.text(), "Only the keyring was updated, because the second password wasn't given. Run sudo pacman -Syu in a terminal to finish the rest.");
    // Anything else that stops the rest already names the command.
    let failed = Problem::Failed("failed to commit transaction".into(), "sudo pacman -Syu".into());
    assert_eq!(failed.clone().after_keyring("sudo pacman -Syu"), failed);
    assert_eq!(Problem::CantAsk("sudo pacman -Syu".into()).after_keyring("sudo pacman -Syu"), Problem::CantAsk("sudo pacman -Syu".into()));

    // The rest failing after the keyring went in: both commands ran, and the second is named.
    let f = Fake::mixtape("partway");
    let p = platform(&f.env);
    f.program("pacman", &format!("echo \"pacman $*\" >> '{}'\ncase \"$*\" in *-Syu*) echo 'error: failed to commit transaction (conflicting files)' >&2; exit 1;; esac", f.dir.join("ran").display()));
    let change = |name: &str| Change { name: name.into(), from: None, to: "2".into(), source: "Arch".into(), size: None };
    let found = Check { changes: vec![change("archlinux-keyring"), change("mesa")], keyrings: vec!["archlinux-keyring".into()], ..Default::default() };
    let e = update(&f.env, &p, &found, Ask::Window, &|_| {}).unwrap_err();
    assert_eq!(f.ran(), ["pacman -Sy --needed --noconfirm -- archlinux-keyring", "pacman -Syu --noconfirm"]);
    assert_eq!(e, Problem::Failed("failed to commit transaction (conflicting files)".into(), "sudo pacman -Syu".into()));
}

#[test]
fn freebsd_reads_pkgs_dry_run() {
    let f = Fake::new("freebsd", "NAME=FreeBSD\nVERSION=\"15.2-RELEASE\"\nID=freebsd\nPRETTY_NAME=\"FreeBSD 15.2-RELEASE\"\n");
    f.program(
        "pkg",
        &format!(
            "echo \"pkg $*\" >> '{}'\ncase \"$*\" in\n  'upgrade -n') echo 'pkg: Insufficient privileges to update the repository catalogue' >&2; exit 77;;\n  'upgrade -n -U') printf 'Checking for upgrades (3 candidates): done\\nThe following 3 package(s) will be affected (of 0 checked):\\n\\nNew packages to be INSTALLED:\\n\\tlibnew: 1.0 [FreeBSD]\\n\\nInstalled packages to be UPGRADED:\\n\\tcurl: 8.19.0 -> 8.19.1 [FreeBSD]\\n\\tFreeBSD-kernel-generic: 15.2 -> 15.2p1 [FreeBSD-base]\\n\\nNumber of packages to be upgraded: 2\\n\\n45 MiB to be downloaded.\\n'; exit 1;;\n  'upgrade -y') echo 'Upgrading curl';;\nesac",
            f.dir.join("ran").display()
        ),
    );
    let p = platform(&f.env);
    assert_eq!((p.system, p.backend, p.ours()), (System::FreeBsd, Some(Backend::Pkg), false));
    let found = check(&f.env, &p).unwrap();
    let rows: Vec<(&str, Option<&str>, &str)> = found.changes.iter().map(|c| (c.name.as_str(), c.from.as_deref(), c.to.as_str())).collect();
    assert_eq!(rows, [("libnew", None, "1.0"), ("curl", Some("8.19.0"), "8.19.1"), ("FreeBSD-kernel-generic", Some("15.2"), "15.2p1")]);
    assert_eq!(found.reboot, Some(Reboot::Kernel));
    update(&f.env, &p, &found, Ask::Window, &|_| {}).unwrap();
    assert_eq!(f.ran().last().map(String::as_str), Some("pkg upgrade -y"));
}

#[test]
fn names_say_when_a_restart_follows() {
    for (name, want) in [
        ("linux", Some(Reboot::Kernel)),
        ("linux-cachyos", Some(Reboot::Kernel)),
        ("linux-lts", Some(Reboot::Kernel)),
        ("kernel-core", Some(Reboot::Kernel)),
        ("linux-cachyos-headers", None),
        ("linux-api-headers", None),
        ("linux-firmware", Some(Reboot::Core)),
        ("glibc", Some(Reboot::Core)),
        ("systemd-libs", Some(Reboot::Core)),
        ("nvidia-utils", Some(Reboot::Core)),
        ("firefox", None),
        ("rivet-shell", None),
    ] {
        assert_eq!(reboot_for(name), want, "{name}");
    }
}

#[test]
fn samples_and_summaries() {
    let (p, found) = sample("mixtape");
    assert!(p.ours() && found.reboot == Some(Reboot::Kernel));
    assert_eq!(found.summary(), t!("system-summary-size", count = 9, size = rivet_i18n::fmt::size(found.download().unwrap())));
    assert!(!sample("other").0.ours() && sample("other").0.other.is_some());
    assert_eq!(Check::from_json(&found.json()), Some(found));
    assert_eq!(Check::default().summary(), t!("system-up-to-date"));
}
