# Rivetsoft on Arch Linux

Rivetsoft's released apps come as Arch packages, in a signed pacman repository named `rivet`. pacman
installs, updates and removes them like any other package, and each new release of an app is in
the repository soon after it's published.

## Add the repository

1. Trust Rivet's signing key, fingerprint
   `9D68 50C3 7B9F 5792 F8B9  5E9F E72B A066 C691 2598`. It's on the website and in this
   repository as [`packaging/arch/rivet.asc`](../packaging/arch/rivet.asc).

   ```sh
   curl -fsSLO https://rivetsoft.org/rivet.asc
   sudo pacman-key --add rivet.asc
   sudo pacman-key --lsign-key 9D6850C37B9F5792F8B95E9FE72BA066C6912598
   ```

2. Add the repository to `/etc/pacman.conf`, after the other repositories:

   ```ini
   [rivet]
   SigLevel = Required DatabaseRequired
   Server = https://github.com/rivetsoft/apps/releases/download/arch
   ```

   pacman then installs nothing from it that the key above didn't sign.

3. Install the whole Rivet desktop, or just the apps you want:

   ```sh
   sudo pacman -Syu rivet-desktop
   sudo pacman -Syu rivet-keyring rivet-files rivet-notes
   ```

Updates come with the rest of your system, through `sudo pacman -Syu`. `rivet-keyring` (which
`rivet-desktop` brings) keeps Rivet's key up to date in pacman's keyring, the way
`archlinux-keyring` does Arch's, so a renewed key arrives with an update.

All of it in one go, as one command:

```sh
curl -fsSL https://rivetsoft.org/rivet.asc | sudo pacman-key --add - \
  && sudo pacman-key --lsign-key 9D6850C37B9F5792F8B95E9FE72BA066C6912598 \
  && printf '\n[rivet]\nSigLevel = Required DatabaseRequired\nServer = https://github.com/rivetsoft/apps/releases/download/arch\n' | sudo tee -a /etc/pacman.conf \
  && sudo pacman -Syu rivet-desktop
```

## The whole desktop

`rivet-desktop` brings everything: Softcore, Rivet Shell, Rivet Greeter with greetd, every
released app below, Rivet Manager included as the system's updater ([System updates](system-updates.md)), Rivet's
wallpapers (`rivet-wallpapers`), its key (`rivet-keyring`), the Noto fonts Rivet's look is
drawn in and the desktop portals. Extras such as PipeWire, NetworkManager, Bluetooth and
matugen are optional: `pacman -Qi rivet-desktop` lists them.

Your login screen lists it as Rivetsoft (`/usr/share/wayland-sessions/rivetsoft.desktop`),
the whole desktop in one entry, and not Softcore, the compositor it runs on: Softcore's own
entry is in `softcore-session`, which only Softcore on its own needs. Updating from an earlier
`rivet-desktop` takes Softcore's entry away with the next `softcore` update, and Rivet Greeter
offers Rivetsoft to whoever signed in to Softcore before.

It also makes Rivetsoft's apps the default for what they open in the Rivetsoft desktop, in
`/usr/share/applications/rivetsoft-mimeapps.list`: Files for folders, Edit for text and code, Notes for
Markdown, Reader for PDFs and comics, Long Shot for pictures, Vice for archives, Calendar for
calendars, and Rivet Terminal as the terminal (`/etc/xdg/xdg-terminals.list`). Your own choices,
in Rivet Shell's Settings → Default Apps or any other desktop's, come first.

To sign in with Rivet Greeter, give greetd Rivet's settings (this replaces /etc/greetd/config.toml) and make greetd your login screen
(`--force` takes the place of the one you have now):

```sh
sudo cp /usr/share/rivet-desktop/greetd.toml /etc/greetd/config.toml
sudo systemctl enable --force greetd.service
```

Or keep your login screen and pick Rivetsoft in its list of sessions.

`sudo pacman -Rns rivet-desktop` removes it and everything it brought that nothing else needs.

To try it before installing, [Rivet Mixtape](https://github.com/rivetsoft/rivet-mixtape) is a
CachyOS-based live ISO with `rivet-desktop` on it. It starts from a USB stick or a virtual
machine, and a restart puts everything back.

### Wallpapers

`rivet-wallpapers` puts Rivet's wallpapers in `/usr/share/backgrounds/rivet`, where Rivet
Shell's wallpaper picker, GNOME and KDE Plasma find them. Rivet Shell starts on `dusk.png` until
you choose another, and Rivet Greeter shows it for anyone who hasn't left a wallpaper yet.

## The apps

| Package | Program | |
| --- | --- | --- |
| `rivet-files` | `rivet-files` | Rivet Files |
| `rivet-notes` | `rivet-notes` | Rivet Notes |
| `rivet-edit` | `rivet-edit` | Rivet Edit |
| `rivet-terminal` | `rivet-terminal` | Rivet Terminal |
| `rivet-ftp` | `rivet-ftp` | Rivet FTP (alpha) |
| `rivet-snip` | `rivet-snip` | Rivet Snip (alpha) |
| `rivet-shell` | `rivet-shell` | Rivet Shell (alpha) |
| `softcore` | `softcore` | Softcore (alpha) |
| `softcore-session` | | Softcore on its own in the login screen's list of sessions |
| `rivet-greeter` | `rivet-greeter` | Rivet Greeter (alpha) |
| `rivet-lockbox` | `rivet-lockbox` | Rivet Lockbox (alpha), with its PAM module; the lines that unlock it at login are yours to add ([keyring.md](keyring.md)) |
| `rivet-vice` | `rivet-vice` | Rivet Vice (alpha) |
| `rivet-calendar` | `rivet-calendar` | Rivet Calendar (alpha) |
| `rivet-color` | `rivet-color` | Rivet Color (alpha) |
| `rivet-fetch` | `rivetfetch` | Rivet Fetch (alpha) |
| `rivet-reader` | `rivet-reader` | Rivet Reader |
| `rivet-longshot` | `rivet-longshot` | Rivet Long Shot (alpha) |
| `rivet-manager` | `rivet-manager` | Rivet Manager (it replaces the `rivet-welcome` package) |
| `rivet-tui` | `rivet-tui` | Rivet Manager TUI (it replaces the `rivetctl` package, and `rivetctl` still runs it) |
| `rivet-build` | `rivet-build` | Rivet Build (alpha; it replaces the `rivet-cli` package, and `rivet` still runs it, so it needs Rivet Files 0.14.0 or later, whose package no longer has a `rivet` program) |
| `rivet-desktop` | | All of the above but `softcore-session`, with greetd, the wallpapers, the key and the Rivetsoft session |
| `rivet-wallpapers` | | Rivet's wallpapers |
| `rivet-cursors` | `rivet-cursors` | Rivet's cursor themes, Modern, Retro, Glass and Beige, for any desktop ([cursors.md](cursors.md)). Built with Softcore, from its next release on |
| `rivet-keyring` | | The key the repository is signed with |

Alpha apps are early: some features are missing or rough, and their READMEs say which. Apps that
haven't been released yet have no package.

## Softcore and Rivet Greeter

`softcore` is the compositor, with its portal settings and the systemd target its session
starts. To sign in to Softcore on its own, install `softcore-session` too, which puts Softcore in
your login screen's list of sessions, and `rivet-shell` for the panel, dock and launcher it
starts: `sudo pacman -S softcore-session rivet-shell`. Updating `softcore` from a package that
had the entry itself takes it away, and pacman says to install `softcore-session` to keep it.

If Softcore is already in that list from its `install.sh`, pacman stops on
`/usr/share/wayland-sessions/softcore.desktop`; run `sudo softcore uninstall --system` first.
In the same way, `rivet-desktop` stops on `/usr/share/wayland-sessions/rivetsoft.desktop` when
Rivet Manager or rivet-tui put Rivetsoft there: remove Softcore in Rivet Manager first.

`rivet-greeter` needs greetd, which it brings, and a compositor to show it in: cage, Sway or
Softcore. The package makes `/var/lib/rivet-greeter`, where each person's wallpaper and look are
left for the login screen, but never changes greetd's settings. To use it, set the default
session in `/etc/greetd/config.toml` (pacman prints these lines too):

```toml
[default_session]
command = "cage -s -- rivet-greeter"
# command = "softcore --greeter rivet-greeter"
user = "greeter"
```

If greetd runs its greeter as an account other than `greeter`, run `sudo rivet-greeter --setup`
once so the login screen can remember each person's desktop. Then change your wallpaper (or run
`rivet-greeter sync`), and if greetd isn't your login manager yet, turn off the old one and turn
greetd on: `sudo systemctl disable gdm` (or sddm, lightdm…), then `sudo systemctl enable greetd`.
Before removing `rivet-greeter`, point greetd's default session at another greeter.

## Rivet Manager and the packages

Rivet Manager installs apps into your home folder (`~/.local/bin`), and pacman installs them
for everyone (`/usr/bin`). Rivet Manager asks pacman which apps are its packages and leaves
those to it. When an app is installed both ways, the copy in your home folder is the one that
runs: on the Stable channel Rivet Manager stops updating it and says so, and removing it in
Rivet Manager puts the package's copy back in use. On the Alpha or Edge channel, which the packages don't
follow, it offers that channel's newer version in your home folder, in front of the package's.

With `rivet-desktop` installed, Rivet Manager is the system's updater: its System view runs
`pacman -Syu` for Arch's, CachyOS's and Rivet's packages, the apps' packages among them, and
updates Flatpak apps after ([System updates](system-updates.md)). The apps it lists as
installed by pacman are left to that update.

## Remove

```sh
sudo pacman -Rns rivet-notes
```

To stop using the repository, remove the apps you installed from it (and `rivet-keyring`), then the `[rivet]` section
from `/etc/pacman.conf`, then `/var/lib/pacman/sync/rivet.db` and
`/var/lib/pacman/sync/rivet.files`. `sudo pacman-key --delete 9D6850C37B9F5792F8B95E9FE72BA066C6912598`
removes the key.

## Build it yourself

The packages are built from the recipes in [packaging/arch](../packaging/arch), each from the
source of the app's release, checked against its checksum. You can build them on your own
computer instead. You need `base-devel`, `git` and `rust` (or `rustup` with a stable toolchain).

One app:

```sh
git clone https://github.com/rivetsoft/apps.git
cd apps/packaging/arch/rivet-notes
makepkg -si
```

The whole repository, in the `apps` folder:

```sh
utilities/rivet-dev arch-repo
```

That builds every app into `dist/arch`; name the ones you want to build fewer
(`utilities/rivet-dev arch-repo notes files`). It asks for your password to install, with
pacman, what each app needs to build and run. The apps share most of their code, so it's built
once for all of them. A repository you build is unsigned, so add it with its full path and
`SigLevel = Optional TrustAll` instead of the section above:

```ini
[rivet]
SigLevel = Optional TrustAll
Server = file:///home/you/apps/dist/arch
```

## For maintainers

### How the repository is kept

The [Arch repository workflow](../.github/workflows/arch.yml) builds the packages in an
`archlinux:base-devel` container and keeps them on one rolling release, tagged `arch`. That tag
has no `-v`, so Rivet Manager, the website and the Release workflow pass over it, as they do edge
builds. The release is a pre-release and never the latest.

- **A published app release** (`utilities/rivet-dev live`) starts it. It points every
  PKGBUILD at its app's newest tag, builds each app whose version isn't in the repository yet,
  signs the packages and the database, installs one with pacman as a check, then uploads the new
  files and removes the ones the database no longer lists. Releases published together all get
  in, whichever run comes last.
- **Actions → Arch repository → Run workflow** rebuilds the apps named, or `all`. With **dry
  run** it builds and checks with a throwaway key and publishes nothing.
- **A pull request** that changes the packaging builds every package in a clean container, so a
  missing dependency shows before merging. It signs them with a key made for that run and
  deleted at its end, installs one with `SigLevel = Required`, checks that pacman refuses it
  unsigned or signed by another key, and publishes nothing.

The apps' recipes are written by `utilities/lib/arch.sh` from the names in
[`utilities/lib/apps.sh`](../utilities/lib/apps.sh), so held apps get none.
`rivet-desktop`, `rivet-wallpapers` and `rivet-keyring` are written by hand and built from the
files beside them (the wallpapers from `docs/mascot/wallpaper`, the key from `rivet.asc`), with
every `all` build. Raise a package's `pkgver` to publish a change to it: a version already in
the repository isn't built again. When an app is released for the first time or held, change
`rivet-desktop`'s depends, and a Rivet's computer's list (`crates/rivet-computer/image/contents`), which
a test holds to them: the computer builds the same releases, on Debian; `sh utilities/lib/arch.sh check` (run by every build of it) fails
when they don't match the released apps, or when its `mimeapps.list` gives an app a type its
desktop file doesn't list. An app whose hold has just been lifted can go into `rivet-desktop`'s
depends before its first release: until then the repository keeps the `rivet-desktop` it has,
and that release's run builds the app and the new `rivet-desktop` together. Change a package's
description or dependencies in `arch.sh`, not in its PKGBUILD, and after a release run
`utilities/rivet-dev arch-pkgbuild notes` (or `all`) so the PKGBUILDs here match what the
workflow builds. Packages are built with
[`packaging/arch/makepkg.conf`](../packaging/arch/makepkg.conf): Arch's flags for any x86-64
computer, so a distribution that builds for its own processor (CachyOS's `-march=native`)
doesn't make packages that only run there.

### The signing key

The packages and the database are signed with the key in `packaging/arch/rivet.asc` (ed25519,
expires 2029-12-09). The website serves the same file as `rivet.asc` (`public/rivet.asc` in
rivetsoft/rivetsoft.github.io), so change both together. Its private half is the `RIVET_ARCH_SIGNING_KEY` secret, armored and
without a passphrase. The workflow refuses to publish when the secret is missing or isn't the key
in `rivet.asc`, so the repository is never online unsigned.

Before the key expires, extend it (`gpg --quick-set-expire`), commit the new `rivet.asc`, raise
`rivet-keyring`'s `pkgver` (the date) and update the secret: people with `rivet-keyring` get the
new date with their next update, and others run `sudo pacman-key --add rivet.asc` again. To
change to a different key, add its fingerprint to `_trusted` in `rivet-keyring`'s PKGBUILD
and release that while the old key still signs, so everyone trusts the new one before it's used.

On a computer, `GPGKEY=FINGERPRINT utilities/rivet-dev arch-repo` signs the same way, with a key
in your own keyring.
