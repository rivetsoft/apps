# Distributing Rivet Files

The AppImage and the `.tar.gz` archive stay as they are. Flatpak and Arch packages are added beside them. On Arch, Rivet Files is a package in Rivet's signed pacman repository ([docs/arch.md](../../../docs/arch.md)), which the Arch repository workflow keeps. Flathub can't be published from this repository alone.

## What the sandbox allows

The manifest grants `--filesystem=host` plus `host-os` and `host-etc`, because a file manager has to read and write the computer's files. Inside the sandbox Rivet also ignores Flatpak's private `XDG_CONFIG_HOME` and `XDG_DATA_HOME`, so these stay on the real home directory:

| Feature | Where it lives | In the Flatpak |
| --- | --- | --- |
| Browsing home and other folders | `/home`, and any path you type | Read and write, including `/mnt`, `/media` and `/run/media` |
| Trash | `~/.local/share/Trash` | The desktop Trash, shared with other file managers |
| Drives | mount points from `/proc/self/mounts` | Listed when they are mounted in those directories. Unmount calls `udisksctl`, which is not inside the runtime, so Unmount can fail even though the drive opens |
| Icon theme | `~/.icons`, `~/.local/share/icons`, and the host theme under `/run/host/usr/share/icons` | Read from the host. GNOME's theme name is read from the host dconf |
| matugen, Noctalia, GTK colors | `~/.config/rivet`, `~/.config/gtk-3.0`, `~/.config/gtk-4.0`, `~/.config/matugen` | Read and watched on the real files, so a theme tool that rewrites them restyles Rivet |

Flatpak cannot put the host's `/usr` and `/etc` at `/usr` and `/etc`, because those paths are the runtime. The sidebar entry **Host system files** opens `/run/host`, which is the computer's `/usr`, `/bin` and `/etc`.

Opening a file uses the runtime's `xdg-open`, which asks the desktop portal to launch the usual application. **Open With** a specific program, and **Open in Terminal**, start a host binary by its path. Those binaries are not in the sandbox, so those two actions do not work in the Flatpak. Default open, browsing, copy, and Trash do.

Build it from this checkout:

```sh
flatpak install -y flathub org.freedesktop.Platform//26.08 org.freedesktop.Sdk//26.08 org.freedesktop.Sdk.Extension.rust-stable//26.08 org.flatpak.Builder
flatpak run org.flatpak.Builder --force-clean --install --user flatpak-build apps/rivet-files/packaging/flatpak/io.github.rivetsoft.rivet-files.yml
flatpak run io.github.rivetsoft.rivet-files
```

CI builds `rivet-files.flatpak` on pull requests and attaches that file to a published GitHub release. Installing the tarball and the AppImage on clean distros and opening them under X11 and Wayland, plus an optional Flatpak launch, is a separate workflow described in [docs/testing.md](../../../docs/testing.md). It does not run on pull requests.

When `Cargo.lock` gains a crate, add it to the offline crate list (no network during the Flatpak build):

```sh
utilities/rivet-dev flatpak-sources
```

CI does not refresh the list for you, but its Build and test check fails when a crate in `Cargo.lock` is missing from it.

## Submitting to Flathub

This needs the GitHub account that owns the app. Flathub will not accept the pull request from anyone else as an upstream submission, and a file manager is only considered when the upstream author asks for it. Do this yourself in a browser. Flathub's policy also says the manifest in the Flathub repository must not be AI-generated content, and that an agent must not open the pull request. Read the manifest, the desktop file and the metainfo, edit anything you want to change, and submit that reviewed copy.

Wait until the Flatpak path fixes are in a tagged release. The copy in this repo builds the checkout (`type: dir`). Flathub rejects a `dir` source. The submission has to name a git tag and the full commit of that tag.

1. Install [GitHub CLI](https://cli.github.com/) and log in as the owner (`gh auth login`), or use the GitHub website for the fork and the pull request.
2. Confirm two-factor authentication is turned on for that GitHub account. Flathub requires it before they grant write access.
3. Fork `flathub/flathub`. On the website, uncheck **Copy the master branch only** so the `new-pr` branch exists. With the CLI, from an empty directory:

   ```sh
   gh repo fork --clone flathub/flathub
   cd flathub
   git checkout --track origin/new-pr
   git checkout -b add-io.github.rivetsoft.rivet-files new-pr
   ```

4. Copy only these two files into that branch, at the top of the tree (not under `apps/rivet-files/packaging/`):

   - `apps/rivet-files/packaging/flatpak/io.github.rivetsoft.rivet-files.yml`, renamed to `io.github.rivetsoft.rivet-files.yml`
   - `apps/rivet-files/packaging/flatpak/cargo-sources.json`

   Do not copy the Rust source, the icons, or a built Flatpak. Flathub builds from the git tag. The desktop file, metainfo and icons are installed from that tag by the manifest's `build-commands`.

5. In the copied manifest, replace the `dir` source with the release you are shipping. `COMMIT` is the full `git rev-parse vX.Y.Z^{}`:

   ```yaml
       - type: git
         url: https://github.com/rivetsoft/apps.git
         tag: vX.Y.Z
         commit: COMMIT
       - cargo-sources.json
   ```

   If `Cargo.lock` on that tag differs from the one used to generate `cargo-sources.json`, regenerate the JSON from that tag first.

6. Lint it the way Flathub does:

   ```sh
   flatpak install -y flathub org.flatpak.Builder
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest io.github.rivetsoft.rivet-files.yml
   flatpak run org.flatpak.Builder --force-clean --repo=repo build io.github.rivetsoft.rivet-files.yml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder repo repo
   ```

   Fix every error except the three filesystem permissions in the next step. Those stay.

7. The linter reports three errors for permissions a file manager cannot drop: `finish-args-host-filesystem-access`, `finish-args-host-os-filesystem-access`, and `finish-args-host-etc-filesystem-access`. Flathub only ignores those after an exception is merged in [flathub-infra/flatpak-builder-lint](https://github.com/flathub-infra/flatpak-builder-lint), in `flatpak_builder_lint/staticfiles/exceptions.json`. Open that pull request yourself. Flathub says not to have an agent file exception requests. One entry, with a reason in your own words, along these lines: Rivet is a file manager and has to read and write files outside the home directory, including mounted drives (`host`); host icon themes and the MIME database live on the host `/usr` (`host-os`); host `/etc` is the computer's configuration, not the runtime's (`host-etc`).

8. Commit, push the fork, and open a pull request **against `flathub/flathub`'s `new-pr` branch**, not `master`. Title: `Add io.github.rivetsoft.rivet-files`.

   In the description, state that you are the upstream author and that you will maintain the Flatpak. Explain `filesystem=host`: Rivet has to browse, copy and trash files anywhere on the computer, and it has to read the icon theme and the color files in `~/.config`. Mention the limitations above (host `/usr` is under `/run/host`, Unmount may fail, Open With and Open in Terminal do not launch host programs).

9. Answer review comments on that pull request. When a reviewer asks for a test build, comment `bot, build` on the pull request. Do not close and reopen it to update the branch.

10. After it is merged, Flathub creates `flathub/io.github.rivetsoft.rivet-files` and invites the GitHub account. Accept within a week. Later updates are commits to that repository's `master`, not another submission through `new-pr`.

## The app id

Rivet Files' Flatpak id is `io.github.rivetsoft.rivet-files`, under the `rivetsoft` GitHub organization. Bundles up to 0.10.0 used `io.github.ulinaaron.rivet-files`. Flathub's linter turns an `io.github.OWNER.NAME` id into `https://github.com/OWNER/NAME` and needs that page to answer 200 with no redirect, so `https://github.com/rivetsoft/rivet-files` has to exist as a public repository for the lint (and a Flathub submission) to pass.

### Moving from the old id

The old id was never on Flathub, so there is no Flathub app to mark end-of-life. Only people who installed a `rivet-files.flatpak` bundle from a GitHub release have it.

- **The new id says what it replaces.** The metainfo lists `io.github.ulinaaron.rivet-files` under `<replaces>` and `<provides>`, so software centers treat the new app as the old one's successor and keep its reviews. The desktop file carries `X-Flatpak-RenamedFrom=io.github.ulinaaron.rivet-files.desktop;`, so desktops that honor it move dock and favorite pins to the new entry.
- **Bundles cannot switch on their own.** Flatpak's end-of-life rebase (`flatpak build-commit-from --end-of-life-rebase=OLD=NEW`) only acts when the new id is in the same remote, and a bundle installed from a file has an origin remote with no URL. Installing such a rebase bundle records the marker (`flatpak info` shows `End-of-life-rebase`) but `flatpak update` never offers the move, so releases don't ship one.
- **Nothing needs copying.** Rivet ignores Flatpak's per-app `XDG_CONFIG_HOME` and `XDG_DATA_HOME` and keeps its settings, bookmarks, Trash and thumbnails in the real home directory (`~/.config/rivet-files`, `~/.local/share`, `~/.cache`), so both ids see the same files and `~/.var/app/io.github.ulinaaron.rivet-files` holds nothing Rivet needs.

To move, install the new bundle and remove the old app with its empty data folder:

```sh
flatpak install --user rivet-files.flatpak
flatpak uninstall --user --delete-data io.github.ulinaaron.rivet-files
```

If Rivet Files is ever published under one id on a remote with a URL (Flathub or a self-hosted repository) and renamed there later, commit the old id as an end-of-life rebase to the new one in that remote (on Flathub, `flathub.json` with `end-of-life` and `end-of-life-rebase`); Flatpak then offers the switch on update and moves `~/.var/app` itself.

## Publishing to the AUR

Rivet Files isn't on the AUR; Arch users get it from Rivet's pacman repository. These recipes are kept current in case it goes there later. Two packages live here:

- `apps/rivet-files/packaging/aur/rivet-files-bin` installs the release tarball (`rivet-files` plus the desktop file and icons).
- `apps/rivet-files/packaging/aur/rivet-files` builds from the git tag with cargo.

They conflict with each other. `rivet-files-bin` is the one most people want.

The published 0.1.2 tarball was linked on Fedora 44 and does not start on older glibc. Let the portable release go out first. The workflow `.github/workflows/aur-bump.yml` rewrites `pkgver` and the checksums on `main` when a GitHub release is published. If branch protection rejects that push, run `./apps/rivet-files/packaging/aur/bump.sh X.Y.Z` yourself and commit it.

The AUR is a separate git host. This repository cannot push there.

1. Create an account at <https://aur.archlinux.org/register> and add an SSH public key in the account settings.
2. Clone each empty package (the first push creates it) and copy the files from this repo:

   ```sh
   git clone ssh://aur@aur.archlinux.org/rivet-files-bin.git
   cp apps/rivet-files/packaging/aur/rivet-files-bin/PKGBUILD apps/rivet-files/packaging/aur/rivet-files-bin/.SRCINFO rivet-files-bin/
   cd rivet-files-bin
   git add PKGBUILD .SRCINFO
   git commit -m "Initial import of rivet-files-bin 0.1.2"
   git push origin master

   cd ..
   git clone ssh://aur@aur.archlinux.org/rivet-files.git
   cp apps/rivet-files/packaging/aur/rivet-files/PKGBUILD apps/rivet-files/packaging/aur/rivet-files/.SRCINFO rivet-files/
   cd rivet-files
   git add PKGBUILD .SRCINFO
   git commit -m "Initial import of rivet-files 0.1.2"
   git push origin master
   ```

3. For a later release, after `bump.sh` has updated the files here, copy the new `PKGBUILD` and `.SRCINFO` into those clones, commit, and push `master` again.

`.SRCINFO` has to be committed. `makepkg --printsrcinfo > .SRCINFO` on an Arch machine regenerates it; `bump.sh` updates the version and checksum lines in place so you do not need Arch just to bump them.
