# Distributing Rivet Files

The AppImage and the `.tar.gz` archive stay as they are. Flatpak and Arch packages are added beside them. On Arch, Rivet Files is a package in Rivetsoft's signed pacman repository ([docs/arch.md](../../../docs/arch.md)), which the Arch repository workflow keeps. Flathub can't be published from this repository alone.

## What the sandbox allows

| Permission | Why |
| --- | --- |
| `--share=ipc`, `--socket=fallback-x11` | X11 sessions |
| `--socket=wayland` | Wayland sessions |
| `--device=dri` | The window is drawn with OpenGL |
| `--filesystem=host` | A file manager opens, copies, moves and trashes files anywhere the person can, including other disks and their Trash. The portals hand over one chosen file at a time, so they can't list folders |
| `--filesystem=xdg-run/gvfs` | Network shares the desktop has already mounted |
| `--env=DCONF_USER_CONFIG_DIR=.config/dconf` | GNOME keeps the icon theme's name there. The file is read directly, with no dconf bus name |
| `--system-talk-name=org.freedesktop.UDisks2` | Unmounting a drive |

There is no network access and no session bus name. `host-os` and `host-etc` aren't asked for. Flatpak 1.18 still shows the computer's `/usr` and `/etc` under `/run/host` with `host`, and the sidebar's **Host system files** appears where they're there.

Inside the sandbox Rivet ignores Flatpak's private `XDG_CONFIG_HOME` and `XDG_DATA_HOME`, so settings, bookmarks, the Trash and the color files are the real ones in the home folder.

## What the Flatpak leaves out

The sandbox can't start the computer's programs or reach gvfs, so the Flatpak hides:

- Open With, Run and Open in Terminal. Opening a file still works: the desktop portal launches the usual application.
- The Network page and Connect to Server. Shares already connected are listed under Network in the sidebar.
- Preferences → System's launcher entry, default file manager, terminal command and Open and Save window.
- Open in Rivet Edit, Long Shot and Vice.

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

Read [Flathub's requirements](https://docs.flathub.org/docs/for-app-authors/requirements) and [submission steps](https://docs.flathub.org/docs/for-app-authors/submission) first; they change. Two rules decide how this is done:

- **The manifest in the Flathub repository must not contain AI-generated or AI-assisted content**, and disclosing it doesn't help. The manifest here is for CI and the release bundles. Don't copy it into a submission.
- **A person opens the pull request and writes it**, its commit messages and every reply. No AI agent may open, automate or review it. AI-generated material elsewhere in the app has to be disclosed, with the affected parts and roughly how much.

Flathub builds from a tagged release, so wait for a release that contains the metainfo, desktop file and Flatpak changes. `cargo-sources.json` is the output of [flatpak-cargo-generator](https://github.com/flatpak/flatpak-builder-tools/tree/master/cargo) for that tag's `Cargo.lock`. The manifest, `cargo-sources.json` and nothing else go at the top of a branch off `flathub/flathub`'s `new-pr`.

After the merge, the owner of the `rivetsoft` organization accepts the invitation to `flathub/io.github.rivetsoft.rivet-files` and verifies the app in the developer portal by signing in with GitHub.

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

Rivet Files isn't on the AUR; Arch users get it from Rivetsoft's pacman repository. These recipes are kept current in case it goes there later. Two packages live here:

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
