# Rivet on Arch Linux

Rivet's released apps come as Arch packages too, in a pacman repository named `rivet`. Each
package builds the app from the source of its release, checked against the release's checksum,
and pacman then installs, updates and removes it like any other package.

A ready-made repository to download from isn't online yet. Until it is, you build the repository
on your own computer with one command, or build a single app with `makepkg`. Both use the
same recipes, which are in [packaging/arch](../packaging/arch).

## The apps

| Package | Program | |
| --- | --- | --- |
| `rivet-files` | `rivet` | Rivet Files |
| `rivet-notes` | `rivet-notes` | Rivet Notes |
| `rivet-edit` | `rivet-edit` | Rivet Edit |
| `rivet-terminal` | `rivet-terminal` | Rivet Terminal |
| `rivet-ftp` | `rivet-ftp` | Rivet FTP (alpha) |
| `rivet-snip` | `rivet-snip` | Rivet Snip (alpha) |
| `rivet-shell` | `rivet-shell` | Rivet Shell (alpha) |
| `rivet-vice` | `rivet-vice` | Rivet Vice (alpha) |
| `rivet-calendar` | `rivet-calendar` | Rivet Calendar (alpha) |
| `rivet-color` | `rivet-color` | Rivet Color (alpha) |
| `rivet-fetch` | `rivetfetch` | Rivet Fetch (alpha) |
| `rivet-welcome` | `rivet-welcome` | Rivet Welcome (alpha) |

Alpha apps are early: some features are missing or rough, and their READMEs say which. Apps that
haven't been released yet have no package.

## Build one app

You need `base-devel`, `git` and `rust` (or `rustup` with a stable toolchain).

```sh
git clone https://github.com/rivetsoft/apps.git
cd apps/packaging/arch/rivet-notes
makepkg -si
```

`makepkg` downloads the release's source, checks it, builds the app and asks pacman to install
it. Building takes a few minutes. To update, pull the repository and run `makepkg -si` again.

## Build the repository

With the whole repository on your computer, pacman updates every Rivet app with the rest of your
system.

1. Build it. In the `apps` folder:

   ```sh
   utilities/rivet-dev arch-repo
   ```

   That builds every app; name the ones you want instead to build fewer
   (`utilities/rivet-dev arch-repo notes files`). The first build takes a while, because the
   apps share most of their code and it's built once for all of them. The repository is in
   `dist/arch`.

2. Add it to `/etc/pacman.conf`, after the other repositories, with the full path to
   `dist/arch`:

   ```ini
   [rivet]
   SigLevel = Optional TrustAll
   Server = file:///home/you/apps/dist/arch
   ```

   The packages aren't signed yet, which is what the `SigLevel` line allows. Each app's
   source is still checked against its release's checksum when it's built.

3. Install apps from it:

   ```sh
   sudo pacman -Syu rivet-files rivet-notes
   ```

To update, pull the repository, build again (step 1) and run `sudo pacman -Syu`.

## Rivet Welcome and the packages

Rivet Welcome installs apps into your home folder (`~/.local/bin`), and pacman installs them
for everyone (`/usr/bin`). When an app is installed both ways, the copy in your home folder is
the one that runs. Choose one way per app: remove the app in Rivet Welcome before installing its
package, or remove the package before installing the app with Rivet Welcome.

## Remove

```sh
sudo pacman -Rns rivet-notes
```

To stop using the repository, remove the apps you installed from it, then the `[rivet]`
section from `/etc/pacman.conf`, then `/var/lib/pacman/sync/rivet.db` and
`/var/lib/pacman/sync/rivet.files`.

## For maintainers

### Keeping the packages up to date

The recipes are written by `utilities/lib/arch.sh` from the names in
[`utilities/lib/apps.sh`](../utilities/lib/apps.sh), so held apps get none. Change a package's
description or dependencies in `arch.sh`, not in its PKGBUILD.

1. After a release goes live, `utilities/rivet-dev arch-pkgbuild notes` (or `all`) points
   the app's PKGBUILD at its newest tag and writes the source archive's sha256. Commit it in a
   pull request.
2. `utilities/rivet-dev arch-repo` builds the repository in `dist/arch`: one
   `.pkg.tar.zst` per app, and `rivet.db` and `rivet.files` with their `.tar.gz`
   twins, made by `repo-add`. They're plain files, not links, so each can be a release asset.
   It builds with [`packaging/arch/makepkg.conf`](../packaging/arch/makepkg.conf): your own
   `makepkg.conf` with Arch's flags for any x86-64 computer, so a distribution that builds for
   its own processor (CachyOS's `-march=native`) doesn't make packages that only run there.

Nothing is published yet. Hosting the repository would mean uploading every file in
`dist/arch` to one rolling release (a tag with no `-v`, such as `arch`, so Rivet Welcome,
the website and the release workflow pass over it, as they do edge builds) and replacing the old
files each time. People would then use
`Server = https://github.com/rivetsoft/apps/releases/download/arch` instead of the
`file://` line.

### What signing would take

The repository is unsigned, so people must trust whoever serves it. Signing it needs:

1. **A key of its own for the repository.** A new OpenPGP key (ed25519) for "Rivetsoft packages", with
   a signing subkey. The main key stays offline with a revocation certificate; only the subkey is
   used to sign. Who holds the key, and where, is decided before anything is signed.
2. **Signing the packages and the database.** `makepkg --sign` (or `sign` in
   `BUILDENV`, with `GPGKEY` set) writes a `.sig` beside each package, and
   `repo-add --sign --verify` signs `rivet.db` and `rivet.files`. arch.sh would pass
   both through when `GPGKEY` is set, and the `.sig` files go up as assets too.
3. **Signing in GitHub Actions**, if the repository is built there: the subkey as an encrypted
   secret, imported into a throwaway GnuPG home for the run.
4. **Publishing the key**: its fingerprint on the website and in this page, and the key on
   keys.openpgp.org. People then trust it once:

   ```sh
   sudo pacman-key --recv-keys FINGERPRINT
   sudo pacman-key --lsign-key FINGERPRINT
   ```

   and use `SigLevel = Required DatabaseRequired` instead of `Optional TrustAll`. A
   `rivet-keyring` package could later carry the key and its renewals, as Arch's
   `archlinux-keyring` does.
