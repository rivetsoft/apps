# Distributing Rivet Files

The AppImage and the `.tar.gz` archive stay as they are. On Arch, Rivet Files is a package in Rivetsoft's signed pacman repository ([docs/arch.md](../../../docs/arch.md)), which the Arch repository workflow keeps.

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
