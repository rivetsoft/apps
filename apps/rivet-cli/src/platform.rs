//! Bundles, per platform. Only Linux is built so far; macOS and Windows are named so an app's
//! metadata can say them, and are refused until they're written. Everything that belongs to a
//! Linux host (Zig and the glibc a program is linked for, squashfs for AppImages, Arch and
//! Flatpak packaging) stays in [linux].

use std::process::ExitCode;

use crate::Result;
use crate::project::{Platform, Project, Workspace};

/// The bundles each platform has.
pub fn formats(p: Platform) -> &'static [&'static str] {
    match p {
        Platform::Linux => &["appimage", "binary", "tarball", "image", "flatpak", "arch"],
        Platform::Macos => &["app", "dmg"],
        Platform::Windows => &["msi", "zip"],
    }
}

/// `rivet bundle APP [--platform P] [--format F] [--dry-run]`
pub fn bundle(ws: &Workspace, p: &Project, platform: Platform, format: Option<&str>, dry: bool) -> Result<ExitCode> {
    if !p.meta.platforms.contains(&platform) {
        let has: Vec<&str> = p.meta.platforms.iter().map(|x| x.word()).collect();
        return Err(format!("{} isn't made for {} (platforms in its Cargo.toml: {})", p.meta.name, platform.word(), has.join(", ")));
    }
    if let Some(f) = format
        && !formats(platform).contains(&f)
    {
        return Err(format!("{} has no {f} bundle (one of: {})", platform.word(), formats(platform).join(", ")));
    }
    match platform {
        Platform::Linux => linux::bundle(ws, p, format, dry),
        other => Err(format!("{} bundles ({}) aren't built yet: only Linux is, for now (docs/cli.md)", other.word(), formats(other).join(", "))),
    }
}

pub mod linux {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, ExitCode};

    use crate::Result;
    use crate::doctor;
    use crate::forward;
    use crate::project::{AppKind, Mode, Project, Workspace};

    /// The glibc a release program is linked for unless the app says another.
    const GLIBC: &str = "2.31";

    fn squashfs() -> &'static doctor::Dep {
        doctor::tool("squashfs-tools").expect("rivet doctor knows squashfs-tools")
    }

    /// The bundle an app gets when none is named.
    pub fn default_format(p: &Project) -> &'static str {
        match p.meta.kind {
            AppKind::Server | AppKind::Compositor => "binary",
            _ => "appimage",
        }
    }

    pub fn bundle(ws: &Workspace, p: &Project, format: Option<&str>, dry: bool) -> Result<ExitCode> {
        let m = &p.meta;
        let r = &m.release;
        let format = format.unwrap_or_else(|| default_format(p));
        let glibc = r.glibc.as_deref().unwrap_or(GLIBC);
        let link = format!("Build {} with the dist profile, linked for glibc {glibc} with Zig (fetched into ~/.cache/rivet-build the first time)", m.program);
        let steps: Vec<String> = match (format, m.kind) {
            (_, AppKind::ShellPlugin) => return Err(format!("{} is a Rivet Shell plugin: the shell loads it, and it has no bundle of its own", m.name)),
            ("appimage" | "binary", AppKind::Compositor) => {
                return Err(format!("{}'s program needs a newer glibc than the apps': its release archive is built on Ubuntu 24.04 by the Release workflow (rivet release build {})", m.name, m.id));
            }
            ("appimage", AppKind::Server) => return Err(format!("{} is a server, so it has no AppImage: bundle it as binary or image", m.name)),
            ("appimage", kind) => {
                let bundled = if r.bundle.is_empty() { String::new() } else { format!(", with {}", r.bundle.join(", ")) };
                let entry = if kind == AppKind::Gui { "its desktop file and icon" } else { "a hidden desktop file (an AppImage needs one) and its icon" };
                vec![link, format!("Pack it with {entry} and the keyboard libraries{bundled} into dist/{}", p.downloads().into_iter().find(|d| d.ends_with(".AppImage")).unwrap_or_default())]
            }
            ("binary", _) => vec![link],
            ("image", AppKind::Server) => {
                if !p.dir.join("Dockerfile").is_file() {
                    return Err(format!("{} has no Dockerfile to build an image from", m.name));
                }
                vec![format!("Build the container image {}:dev from {}/Dockerfile with podman or docker", r.dist, p.rel)]
            }
            ("image", _) => return Err(format!("only a server bundles to a container image, and {} is a {} program", m.name, m.kind.word())),
            ("tarball", _) => return Err(format!("the release archive is made from a tag, with its notes: rivet release build {} (rivet release {} --dry-run shows the steps)", m.id, m.id)),
            ("flatpak", _) => return Err("the Flatpak is Rivet Files' only, built by CI's Flatpak job from apps/rivet-files/packaging/flatpak".into()),
            ("arch", _) => vec![format!("Build packaging/arch/{}'s PKGBUILD into the rivet pacman repository in dist/arch (rivet arch-repo; needs makepkg)", r.dist)],
            (f, _) => return Err(format!("no {f} bundle on Linux")),
        };
        if dry {
            println!("{} {} for Linux, {format}:", m.name, p.version);
            for (i, s) in steps.iter().enumerate() {
                println!("  {}. {s}", i + 1);
            }
            if format == "appimage" {
                println!("     mksquashfs: {}", if doctor::present(squashfs(), Some(&ws.root)) { "ok" } else { "missing" });
            }
            println!("Dry run: nothing was built.");
            return Ok(ExitCode::SUCCESS);
        }
        if format == "appimage" && !doctor::present(squashfs(), Some(&ws.root)) {
            return Err(format!("an AppImage needs mksquashfs: {} (rivet doctor lists the rest)", doctor::fix(squashfs())));
        }
        if ws.mode == Mode::Single && format != "image" {
            return Err("rivet bundle works in a Rivet workspace for now (docs/cli.md, \"Outside Rivet's repository\")".into());
        }
        match format {
            "appimage" => forward::exec(ws, "appimage", std::slice::from_ref(&m.id)),
            "arch" => forward::exec(ws, "arch-repo", std::slice::from_ref(&m.id)),
            "binary" => {
                let lib = ws.utilities().and_then(|u| u.parent().map(|d| d.join("lib/portable-build.sh"))).ok_or("rivet.toml names no utilities")?;
                let err = Command::new("sh").arg(lib).env("RIVET_PKG", &p.package).env("RIVET_BIN", &m.program).env("RIVET_GLIBC_LINK", r.glibc.as_deref().unwrap_or("")).exec();
                Err(format!("couldn't run portable-build.sh: {err}"))
            }
            "image" => {
                let tool = ["podman", "docker"].into_iter().find(|t| std::env::var_os("PATH").is_some_and(|path| std::env::split_paths(&path).any(|d| d.join(t).is_file()))).ok_or("a container image needs podman or docker")?;
                let err = Command::new(tool).current_dir(&ws.root).args(["build", "-f"]).arg(p.dir.join("Dockerfile")).args(["-t", &format!("{}:dev", r.dist), "."]).exec();
                Err(format!("couldn't run {tool}: {err}"))
            }
            _ => unreachable!("every format above returns or is built here"),
        }
    }
}
