//! What a Rivet computer contains, read from the one list in image/contents, and which image a
//! computer is made from. The list makes image/Containerfile (the container image GitHub builds
//! and publishes) and image/bootstrap.sh (the same contents for a virtual machine), so the two
//! can't drift apart; a test fails while either is stale.
//!
//! The image's version, in image/version, is compiled in as [VERSION]. Each computer made from
//! the image carries it in [VERSION_FILE], and [crate::Computer] checks it once each time the
//! computer wakes, before the first tool call: a computer with another version, or none, is made
//! again from the right image, keeping its home folder.

const CONTENTS: &str = include_str!("../image/contents");

/// The version of the image with the Rivet apps, bumped whenever what's in it must change.
pub const VERSION: &str = include_str!("../image/version").trim_ascii();
/// Where a computer made from the image keeps its version.
pub const VERSION_FILE: &str = "/etc/rivet-computer-version";
/// Where the image is published, without its tag.
pub const REPOSITORY: &str = "ghcr.io/rivetsoft/rivet-computer";
/// The same contents for a virtual machine: run as root, it installs them, and running it again
/// changes nothing.
pub const BOOTSTRAP: &str = include_str!("../image/bootstrap.sh");

/// A Rivet app in the image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    /// Its folder under apps/, where its .desktop files and icons are.
    pub dir: &'static str,
    /// Its cargo package.
    pub package: &'static str,
    pub program: &'static str,
    /// Its name, for a sentence: "Rivet Notes".
    pub name: &'static str,
    /// Whether it has a window, which it can draw to a picture without a screen
    /// (`PROGRAM --screenshot FILE`). The list's `console` entries have none.
    pub window: bool,
}

/// The entries of the list that start with `kind`, each the rest of its line.
fn entries(kind: &str) -> impl Iterator<Item = &'static str> {
    CONTENTS.lines().map(str::trim).filter(|l| !l.starts_with('#')).filter_map(move |l| l.strip_prefix(kind)?.strip_prefix(' ')).map(str::trim)
}

/// The system packages, by their Debian names.
pub fn packages() -> Vec<&'static str> {
    entries("package").collect()
}

/// The Rivet apps, in the list's order.
pub fn apps() -> Vec<App> {
    entries("app")
        .filter_map(|e| {
            let mut p = e.splitn(4, ' ');
            let (dir, package, program, name) = (p.next()?, p.next()?, p.next()?, p.next()?.trim());
            Some(App { dir, package, program, name, window: !entries("console").any(|c| c == program) })
        })
        .collect()
}

/// A program of the screen: the headless session a Rivet's screen tools drive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionProgram {
    /// Its folder in the repository: apps/softcore.
    pub dir: &'static str,
    pub package: &'static str,
    pub program: &'static str,
}

/// The programs of the screen, in the list's order. Empty for an image without one.
pub fn session() -> Vec<SessionProgram> {
    entries("session")
        .filter_map(|e| {
            let mut p = e.split_whitespace();
            Some(SessionProgram { dir: p.next()?, package: p.next()?, program: p.next()? })
        })
        .collect()
}

/// The web browser in the image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Browser {
    /// Its Debian package.
    pub package: &'static str,
    /// The program that starts it, which is also what open_app calls it.
    pub program: &'static str,
    /// Its name, for a sentence: "Chromium".
    pub name: &'static str,
}

/// The web browser, when the image has one.
pub fn browser() -> Option<Browser> {
    entries("browser").find_map(|e| {
        let mut p = e.splitn(3, ' ');
        Some(Browser { package: p.next()?, program: p.next()?, name: p.next()?.trim() })
    })
}

/// The program in the computer that runs the screen and sends it clicks and keys.
pub const SESSION_PROGRAM: &str = "rivet-computer-session";

/// Where the image keeps the week its Debian packages and browser were last fetched in.
pub const REFRESHED_FILE: &str = "/etc/rivet-computer-refreshed";

/// What a provider whose computers take the browser from Debian's packages, not from the image,
/// runs as root after a start: at most once a day, and without being waited for, it installs
/// Debian's newer browser package when there is one. A computer with no network leaves it.
pub fn freshen() -> Option<String> {
    let package = browser()?.package;
    Some(format!(
        "command -v {package} >/dev/null 2>&1 || exit 0; s=/var/lib/rivet-computer-freshened; [ -n \"$(find \"$s\" -mtime -1 2>/dev/null)\" ] && exit 0; touch \"$s\"; (nohup sh -c 'apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --only-upgrade {package}' >/dev/null 2>&1 &); exit 0"
    ))
}

/// The Debian packages the build stage compiles against.
pub fn build_packages() -> Vec<&'static str> {
    entries("build").collect()
}

/// Shared libraries the image carries itself, in /usr/local/lib.
pub fn libraries() -> Vec<&'static str> {
    entries("library").collect()
}

/// The container's first process, which the image brings itself: its Debian package and its
/// program. A container made from the image starts its command through it, so the machine that
/// runs the container needs no init program of its own.
pub fn init() -> Option<(&'static str, &'static str)> {
    entries("init").find_map(|e| {
        let mut p = e.split_whitespace();
        Some((p.next()?, p.next()?))
    })
}

/// The published image at [VERSION]: ghcr.io/rivetsoft/rivet-computer:1.
pub fn published() -> String {
    format!("{REPOSITORY}:{VERSION}")
}

/// Which image a computer is made from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Image {
    /// The plain image, built on this machine from the Containerfile beside this crate, with no
    /// Rivet apps and no version.
    Plain,
    /// The image with the Rivet apps, by name. With `pull`, it's fetched when it isn't on this
    /// machine, and when it can't be, the plain image is used and the log says so. Without, it's
    /// used only when it's already here, and nothing is ever fetched.
    Rivet { name: String, pull: bool },
}

impl Image {
    /// The published image when this machine already has it, else the plain one: what a
    /// desktop's computers are made from, so a desktop never fetches an image it didn't before.
    pub fn when_here() -> Image {
        Image::Rivet { name: published(), pull: false }
    }

    /// `name` (the published image when None), fetched when it isn't here: a server's computers.
    pub fn pulled(name: Option<&str>) -> Image {
        Image::Rivet { name: name.map(str::trim).filter(|n| !n.is_empty()).map_or_else(published, str::to_string), pull: true }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const CONTAINERFILE: &str = r#"# A Rivet computer with the Rivet apps. Made from contents and version beside it by
# `RIVET_COMPUTER_REGENERATE=1 cargo test -p rivet-computer image`: change those, not this file.
#
# Build it from the top of the apps repository:
#
#   podman build -f crates/rivet-computer/image/Containerfile -t rivet-computer .
#
# It compiles the apps (about 4 GB of RAM, many minutes), so GitHub builds it
# (.github/workflows/rivet-computer-image.yml) and servers pull it. No engine is installed and no
# sign-in goes in: the engines stay outside the computer and reach it only through its tools.

FROM docker.io/library/rust:1-slim-bookworm AS build
# What the compositor is compiled against. Debian 12 has no libdisplay-info, so it comes from
# bookworm-backports, and the image carries the library itself (/usr/local/lib).
RUN echo "deb http://deb.debian.org/debian bookworm-backports main" > /etc/apt/sources.list.d/backports.list \
 && apt-get update \
 && apt-get install -y --no-install-recommends {build} \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY . .
# The cache mounts keep crates and compiled dependencies between builds on the same machine.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    set -e; \
    cargo build --release --locked {cargo}; \
    mkdir -p /out/usr/local/bin /out/usr/local/lib /out/usr/local/share/applications /out/usr/local/share/icons/hicolor/scalable/apps /out/etc; \
    for program in {programs}; do install -s -m 755 "target/release/$program" /out/usr/local/bin/; done; \
    for library in {libraries}; do cp -L "$(find /usr/lib -name "$library" | head -n 1)" /out/usr/local/lib/; done; \
    for dir in {dirs}; do \
      cp "apps/$dir"/data/*.desktop /out/usr/local/share/applications/; \
      cp "apps/$dir"/data/*.svg /out/usr/local/share/icons/hicolor/scalable/apps/; \
      if [ -d "apps/$dir/data/icons" ]; then cp -r "apps/$dir/data/icons/." /out/usr/local/share/icons/; fi; \
    done; \
    cp -r crates/rivet-computer/image/files/. /out/; \
    echo {version} > /out/etc/rivet-computer-version

FROM docker.io/library/debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends {packages} {init_package} \
 && rm -rf /var/lib/apt/lists/*
ENV HOME=/home/rivet LANG=C.UTF-8 PIP_BREAK_SYSTEM_PACKAGES=1
# The plain user the Rivet's programs run as. The container's first process stays root, which
# hands a home folder kept from before to this user when the computer starts.
RUN useradd --uid 1000 --user-group --home-dir /home/rivet --shell /bin/bash rivet \
 && mkdir -p /home/rivet && chown rivet:rivet /home/rivet
WORKDIR /home/rivet
{browser_layer}# Everything of Rivet's is in this one layer, which is what bootstrap.sh takes from it.
COPY --link --from=build /out/ /
RUN ldconfig
LABEL org.opencontainers.image.title="Rivet computer" org.opencontainers.image.version="{version}"
# The first process: it passes signals on to the command and reaps what the Rivet's programs
# leave behind, so the machine that runs the container needs no init program of its own.
ENTRYPOINT ["{init}", "--"]
CMD ["sleep", "infinity"]
"#;

    const BOOTSTRAP: &str = r##"#!/bin/sh
# Makes a fresh Debian (12 or later) or Ubuntu (24.04 or later) machine into a Rivet computer at
# version {version}: the same packages and Rivet apps as the container image, and the same
# /etc/rivet-computer-version. Made from contents and version beside it by
# `RIVET_COMPUTER_REGENERATE=1 cargo test -p rivet-computer image`: change those, not this file.
#
# Run it as root, from cloud-init or over SSH. Once it has run, running it again changes nothing.
# The apps aren't compiled here: they're taken from the last layer of the published image at this
# version, which is checked against its digest. Nothing here listens on a port.
#
# RIVET_COMPUTER_REGISTRY (https://ghcr.io) and RIVET_COMPUTER_REPOSITORY (rivetsoft/rivet-computer)
# name another registry and image.
set -eu

version={version}
registry=${RIVET_COMPUTER_REGISTRY:-https://ghcr.io}
repository=${RIVET_COMPUTER_REPOSITORY:-rivetsoft/rivet-computer}
programs="{programs}"
packages="{packages}"
browser="{browser}"

say() { printf 'rivet-computer: %s\n' "$*" >&2; }

if [ "$(id -u)" != 0 ]; then
    say "Run this as root."
    exit 1
fi

current=1
[ "$(cat /etc/rivet-computer-version 2>/dev/null || true)" = "$version" ] || current=0
for program in $programs; do
    [ -x "/usr/local/bin/$program" ] || current=0
done
if [ "$current" = 1 ]; then
    say "This machine is a Rivet computer at version $version already."
    exit 0
fi

export DEBIAN_FRONTEND=noninteractive
apt-get update
# shellcheck disable=SC2086
apt-get install -y --no-install-recommends $packages
# The web browser comes from the system's own archive, which keeps it patched. A system with no
# package by that name goes without, and the browser tools say the computer has no web browser.
if [ -n "$browser" ] && ! apt-get install -y --no-install-recommends "$browser"; then
    say "There's no $browser package for this system, so this computer has no web browser."
fi
# The plain user the Rivet's programs run as, which a provider may have made already.
id -u rivet >/dev/null 2>&1 || useradd --uid 1000 --user-group --home-dir /home/rivet --shell /bin/bash rivet || useradd --user-group --home-dir /home/rivet --shell /bin/bash rivet

arch=$(dpkg --print-architecture)
case "$arch" in
    amd64 | arm64) ;;
    *)
        say "There's no Rivet computer image for $arch."
        exit 1
        ;;
esac

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# A registry that wants a token for pulling gives one to anyone for a public image.
token=$(curl -fsS "$registry/token?scope=repository:$repository:pull" 2>/dev/null | jq -r '.token // empty' 2>/dev/null || true)

get() {
    if [ -n "$token" ]; then
        curl -fsSL --retry 3 -H "Authorization: Bearer $token" -H "Accept: $2" -o "$3" "$registry/v2/$repository/$1"
    else
        curl -fsSL --retry 3 -H "Accept: $2" -o "$3" "$registry/v2/$repository/$1"
    fi
}

one="application/vnd.oci.image.manifest.v1+json,application/vnd.docker.distribution.manifest.v2+json"
get "manifests/$version" "application/vnd.oci.image.index.v1+json,application/vnd.docker.distribution.manifest.list.v2+json,$one" "$work/index.json"
digest=$(jq -r --arg arch "$arch" '.manifests[]? | select(.platform.os == "linux" and .platform.architecture == $arch) | .digest' "$work/index.json" | head -n 1)
if [ -n "$digest" ]; then
    get "manifests/$digest" "$one" "$work/manifest.json"
else
    cp "$work/index.json" "$work/manifest.json"
fi
get "blobs/$(jq -r '.config.digest' "$work/manifest.json")" "*/*" "$work/config.json"
if [ "$(jq -r '.architecture' "$work/config.json")" != "$arch" ]; then
    say "The Rivet computer image at version $version has nothing for $arch."
    exit 1
fi

# Rivet's own files are all in one layer, near the end; the layers before it are Debian's.
found=""
for layer in $(jq -r '.layers[].digest' "$work/manifest.json" | tac); do
    get "blobs/$layer" "*/*" "$work/layer"
    if [ "sha256:$(sha256sum "$work/layer" | cut -d ' ' -f 1)" != "$layer" ]; then
        say "A layer of the Rivet computer image didn't match its digest, so nothing was installed."
        exit 1
    fi
    if tar -tzf "$work/layer" | grep -Eq '^(\./)?etc/rivet-computer-version$'; then
        found=$layer
        break
    fi
done
if [ -z "$found" ]; then
    say "The Rivet computer image at version $version has no Rivet apps in it."
    exit 1
fi
mkdir "$work/root"
tar -xzf "$work/layer" -C "$work/root" --no-same-owner
if [ "$(cat "$work/root/etc/rivet-computer-version")" != "$version" ]; then
    say "The image tagged $version holds another version of the Rivet apps, so nothing was installed."
    exit 1
fi

for program in $programs; do
    install -m 755 "$work/root/usr/local/bin/$program" /usr/local/bin/
done
mkdir -p /usr/local/share /usr/local/lib /home/rivet /run/rivet-computer
# The rest of the image's programs: what tells the Rivet why apt-get and sudo aren't for it.
cp -R "$work/root/usr/local/bin/." /usr/local/bin/
cp -R "$work/root/usr/local/share/." /usr/local/share/
cp -R "$work/root/usr/local/lib/." /usr/local/lib/
# Settings: the browser's policies, the path to what the Rivet installs in its home folder, and
# the screen session's folder, which is made again each time the machine starts.
for dir in chromium profile.d tmpfiles.d; do
    if [ -d "$work/root/etc/$dir" ]; then
        mkdir -p "/etc/$dir"
        cp -R "$work/root/etc/$dir/." "/etc/$dir/"
    fi
done
chown rivet: /run/rivet-computer
chmod 700 /run/rivet-computer
# A home folder kept from when programs here ran as root is handed to the user: only what isn't
# the user's yet, and the folder itself last, so a run that stopped partway picks up from there.
if [ "$(stat -c %U /home/rivet)" != rivet ]; then
    find /home/rivet -xdev -mindepth 1 ! -user rivet -exec chown -h rivet: {} +
    chown rivet: /home/rivet
fi
ldconfig
# Written last, so a run that stops partway is run again in full.
cp "$work/root/etc/rivet-computer-version" /etc/rivet-computer-version
say "This machine is a Rivet computer at version $version."
"##;

    fn render(template: &str) -> String {
        let apps = apps();
        let session = session();
        let cargo: Vec<&str> = apps.iter().map(|a| a.package).chain(session.iter().map(|s| s.package)).collect();
        let programs: Vec<&str> = apps.iter().map(|a| a.program).chain(session.iter().map(|s| s.program)).collect();
        let (init_package, init) = init().expect("image/contents names the container's init");
        template
            .replace("{init_package}", init_package)
            .replace("{init}", init)
            .replace("{browser_layer}", &browser().map(|b| format!("# The web browser, in a layer of its own after the other packages. GitHub's builds set REFRESH\n# to the week, so once a week this layer is built again and not taken from the build's cache:\n# it takes Debian's security fixes, for the browser and for the packages above. The Rivet apps'\n# layer below is linked, so a machine that has it doesn't fetch it again.\nARG REFRESH=0\nRUN echo \"$REFRESH\" > {} \\\n && apt-get update \\\n && apt-get upgrade -y \\\n && apt-get install -y --no-install-recommends {} \\\n && rm -rf /var/lib/apt/lists/*\n", REFRESHED_FILE, b.package)).unwrap_or_default())
            .replace("{browser}", browser().map_or("", |b| b.package))
            .replace("{version}", VERSION)
            .replace("{packages}", &packages().join(" "))
            .replace("{build}", &build_packages().join(" "))
            .replace("{libraries}", &libraries().join(" "))
            .replace("{cargo}", &cargo.iter().map(|p| format!("-p {p}")).collect::<Vec<_>>().join(" "))
            .replace("{programs}", &programs.join(" "))
            .replace("{dirs}", &apps.iter().map(|a| a.dir).collect::<Vec<_>>().join(" "))
    }

    #[test]
    fn the_list_has_packages_apps_and_a_version() {
        assert!(!VERSION.is_empty() && VERSION.bytes().all(|b| b.is_ascii_digit()), "image/version holds one number: {VERSION:?}");
        assert!(packages().contains(&"ca-certificates") && packages().iter().all(|p| !p.contains(' ')));
        let apps = apps();
        assert_eq!(apps[1], App { dir: "rivet-files", package: "rivet-files", program: "rivet-files", name: "Rivet Files", window: true });
        assert!(apps.iter().any(|a| a.program == "rivetctl" && !a.window), "rivetctl runs in a terminal");
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for a in &apps {
            assert!(root.join("apps").join(a.dir).join("Cargo.toml").is_file(), "apps/{} is an app", a.dir);
        }
        let session = session();
        assert!(session.iter().any(|s| s.program == SESSION_PROGRAM) && session.iter().any(|s| s.program == "softcore"), "{session:?}");
        for s in &session {
            assert!(root.join(s.dir).join("Cargo.toml").is_file(), "{} is a package", s.dir);
            assert!(apps.iter().all(|a| a.program != s.program), "{} isn't offered as an app", s.program);
        }
        assert!(build_packages().contains(&"libdisplay-info-dev/bookworm-backports") && libraries() == ["libdisplay-info.so.2"]);
        assert_eq!(init(), Some(("tini", "/usr/bin/tini")));
        assert_eq!(browser(), Some(Browser { package: "chromium", program: "chromium", name: "Chromium" }));
        let files = Path::new(env!("CARGO_MANIFEST_DIR")).join("image/files");
        let policies: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(files.join("etc/chromium/policies/managed/rivet-computer.json")).unwrap()).expect("the browser's policies are JSON");
        assert!(policies["BrowserSignin"] == 0 && policies["SyncDisabled"] == true && policies["MetricsReportingEnabled"] == false && policies["DnsOverHttpsMode"] == "off", "no sign-in, sync, reporting or DNS of its own");
        assert_eq!(policies["DownloadDirectory"], format!("{}/Downloads", crate::HOME));
        let entry = std::fs::read_to_string(files.join("usr/local/share/applications/chromium.desktop")).unwrap();
        assert!(entry.contains(&format!("Exec={SESSION_PROGRAM} browser show %U")), "the dock starts the browser the tools drive");
        let plain = include_str!("../Containerfile");
        assert!(plain.contains(" tini ") && plain.contains(r#"ENTRYPOINT ["/usr/bin/tini", "--"]"#), "the plain image starts through the same init");
        assert_eq!(published(), format!("ghcr.io/rivetsoft/rivet-computer:{VERSION}"));
        assert_eq!(Image::pulled(Some(" ")), Image::Rivet { name: published(), pull: true });
        assert_eq!(Image::pulled(Some("registry.example/rivet-computer:7")), Image::Rivet { name: "registry.example/rivet-computer:7".into(), pull: true });
    }

    #[test]
    fn the_image_workflow_builds_on_main_when_an_app_in_the_image_changes() {
        let workflow = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/rivet-computer-image.yml")).unwrap();
        for a in apps() {
            assert!(workflow.contains(&format!("      - apps/{}/**\n", a.dir)), "the workflow's paths name apps/{}", a.dir);
        }
        for s in session().iter().filter(|s| s.dir.starts_with("apps/")) {
            assert!(workflow.contains(&format!("      - {}/**\n", s.dir)), "the workflow's paths name {}", s.dir);
        }
    }

    /// The image and the bootstrap script are made from the list. With RIVET_COMPUTER_REGENERATE=1
    /// this writes them; without, it fails while either is stale.
    #[test]
    fn the_image_and_the_bootstrap_script_are_made_from_the_list() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("image");
        let mut stale = Vec::new();
        for (name, template) in [("Containerfile", CONTAINERFILE), ("bootstrap.sh", BOOTSTRAP)] {
            let path = dir.join(name);
            let want = render(template);
            if std::env::var_os("RIVET_COMPUTER_REGENERATE").is_some() {
                std::fs::write(&path, &want).unwrap();
            } else if std::fs::read_to_string(&path).ok().as_deref() != Some(want.as_str()) {
                stale.push(name);
            }
        }
        assert!(stale.is_empty(), "{} out of date with image/contents and image/version. Run: RIVET_COMPUTER_REGENERATE=1 cargo test -p rivet-computer image", stale.join(" and "));
    }
}
