# Rivetsoft on Debian, Ubuntu and openSUSE

Rivetsoft's released apps and the whole desktop come as packages for Debian 13, Ubuntu 24.04,
Ubuntu 26.04 and openSUSE Tumbleweed, on x86_64 and aarch64. They're built on the
[openSUSE Build Service](https://build.opensuse.org/project/show/home:ulinaaron:rivetsoft) (OBS),
which signs each repository with its own key, so apt and zypper install, update and remove them
like any other package.

## Add the repository

Debian 13 (for Ubuntu, use `xUbuntu_24.04` or `xUbuntu_26.04` in place of `Debian_13`):

```sh
repo=https://download.opensuse.org/repositories/home:/ulinaaron:/rivetsoft/Debian_13
sudo install -dm755 /etc/apt/keyrings
curl -fsSL "$repo/Release.key" | sudo gpg --dearmor -o /etc/apt/keyrings/rivetsoft.gpg
echo "deb [signed-by=/etc/apt/keyrings/rivetsoft.gpg] $repo/ /" | sudo tee /etc/apt/sources.list.d/rivetsoft.list
sudo apt update
sudo apt install rivetsoft-desktop
```

openSUSE Tumbleweed:

```sh
sudo zypper addrepo https://download.opensuse.org/repositories/home:ulinaaron:rivetsoft/openSUSE_Tumbleweed/home:ulinaaron:rivetsoft.repo
sudo zypper refresh
sudo zypper install rivetsoft-desktop
```

or just the apps you want (`rivet-files rivet-notes`). Updates come with the rest of the
system's.

## The whole desktop

`rivetsoft-desktop` (which `apt install rivet-desktop` also finds, the Arch name) brings Softcore,
Rivet Shell, Rivet Greeter with greetd, Rivet Lockbox, Rivetsoft's released apps, Rivetsoft's
wallpapers, the Noto fonts and the desktop portal, and recommends PipeWire, NetworkManager,
Bluetooth, power profiles and the rest, as on Fedora ([fedora.md](fedora.md#the-whole-desktop)).
It adds Rivetsoft to the login screen's sessions.

To sign in with Rivet Greeter, give greetd Rivetsoft's settings (this replaces
`/etc/greetd/config.toml`) and make greetd your login screen:

```sh
sudo cp /usr/share/rivetsoft-desktop/greetd.toml /etc/greetd/config.toml
sudo systemctl enable --force greetd.service
```

greetd runs the login screen as `_greetd` on Debian and Ubuntu and as `greeter` on openSUSE, and
each package's settings already say so.

Debian and Ubuntu don't package xwayland-satellite, which Softcore runs X11 programs with,
so programs that only speak X11 don't open in Softcore there until it's installed another way.
openSUSE has it, and `rivetsoft-desktop` recommends it there.

### Unlocking Rivet Lockbox at login

On Debian and Ubuntu, `rivet-lockbox` adds its PAM lines itself with `pam-auth-update`, as GNOME
Keyring's package does: the login password unlocks the keyring for every login screen, and
`passwd` changes its password too. `sudo pam-auth-update` turns it off or on again.

On openSUSE the module is in `/usr/lib64/security` and greetd's PAM file is
`/usr/lib/pam.d/greetd`. `sudo rivet-greeter --setup` offers to add the lines, or copy the file to
`/etc/pam.d` and add them as [fedora.md](fedora.md#unlocking-rivet-lockbox-at-login) shows.

## Rivet Manager and the packages

As on Fedora: apps from these packages are the system's, and Rivet Manager and rivet-tui leave
their updates to apt or zypper ([fedora.md](fedora.md#rivet-manager-and-the-packages)).

## How they're made

One OBS package per released app, plus `rivetsoft-desktop` and `rivet-wallpapers`, in
`home:ulinaaron:rivetsoft`. Each holds both recipes, and OBS picks the one for the distribution:

- **Debian and Ubuntu:** a `.dsc` source package built from `packaging/debian/<package>`, a
  `debian/` folder written by `utilities/rivet-dev deb-source` from the same plan as the Fedora
  spec (what to build and install, in `utilities/lib/fedora.sh`) and the Debian names in
  `utilities/lib/debian.sh`. `rivetsoft-desktop` and `rivet-wallpapers` are written by hand;
  `utilities/rivet-dev deb-check` fails when `rivetsoft-desktop` doesn't depend on every released
  app or when a folder builds a different release than its Fedora spec.
- **openSUSE Tumbleweed:** the Fedora spec itself (`packaging/fedora`). What differs on openSUSE
  (package names, greetd's account) is behind `%if 0%{?suse_version}`.

An app that was renamed also makes an empty Debian package under its old name (`rivetctl`,
`rivet-cli`), which depends on the new one. apt doesn't swap a package for one of another name,
as dnf, zypper and pacman do, so that package is what brings the new one in with `apt upgrade`;
it can be removed afterwards. Keep it for as long as somebody may still have the old package.

Both build the release tag's source archive (checked against `packaging/fedora/<package>/sources`)
with every crate vendored, offline. `utilities/rivet-dev obs-source PKG DIR` makes what OBS builds
from: the spec, the `.dsc`, and the tarballs they share (`PKG_VERSION.orig.tar.gz`, the archive;
`PKG_VERSION.orig-vendor.tar.xz`, the crates; PDFium for Reader) plus the `debian/` folder.

### Rust

The apps need Rust 1.95 (`RUST_MIN` in `utilities/lib/fedora.sh`). Each distribution has one in
its own archive, so OBS needs nothing extra:

| | Rust | From |
| --- | --- | --- |
| Debian 13 | 1.96 | `rustc-web` and `cargo-web`, in main (they provide `rustc` and `cargo`) |
| Ubuntu 24.04, 26.04 | 1.97 | `rustc-1.97` and `cargo-1.97`, in the -updates pocket's universe |
| openSUSE Tumbleweed | current | `rust` and `cargo` |

`Build-Depends` names them in that order (`cargo-1.97 | cargo-web (>= 1.95) | cargo (>= 1.95)`),
and `debian/rules` puts Ubuntu's `/usr/lib/rust-1.97/bin` in front of `PATH`. Backports stay
out of the project's repositories: a package built against a backported library would need
backports to install.

### From this repository to OBS

```mermaid
flowchart LR
  PR[pull request changes packaging/debian or packaging/fedora] --> M[merged to main]
  M --> W[obs.yml: obs-source, PKG.tar on the obs release]
  W -->|runservice token| S[OBS runs the package's _service]
  S -->|downloads PKG.tar, unpacks it| B[OBS builds for each distribution and signs]
```

- When an app's release goes live, the OBS packages workflow (`obs.yml`) writes its spec and
  Debian folder again from the tag and sends the package to OBS, as below; the Fedora packages
  workflow commits the same two files to main. To write them yourself (after changing the
  scripts, say), run `utilities/rivet-dev fedora-spec APP` and `utilities/rivet-dev deb-source
  APP` and open a pull request: the workflow makes the sources of the packages it changes and of
  the quick ones, builds the quick ones offline in Debian 13, Ubuntu 24.04 and Tumbleweed and
  installs them.
- Once it's merged, the workflow makes each changed package's sources, packs them as `PKG.tar` on
  the rolling `obs` release, and asks OBS to run that package's `_service`
  (`packaging/obs/_service`), which downloads the tar and unpacks it. OBS then builds it for every
  repository, and rebuilds what depends on it. Running the workflow by hand sends the packages you
  name, or all of them.
- Asking OBS takes the `OBS_TOKEN` secret: a runservice token, which can only make OBS run a
  package's service. It can't change a package's files, settings or the project.

### Setting up OBS

`packaging/obs/setup.sh` does it through OBS's API, from a whole checkout of this repository (it
reads `packaging/debian` too), with the account's password in `OBS_PASSWORD`:

```sh
OBS_PASSWORD=… sh packaging/obs/setup.sh
```

It sets the project's repositories from `packaging/obs/_meta` and its config from `_config`, adds
a package for each folder in `packaging/debian`, puts its `_service` there when OBS's copy differs
from `packaging/obs/_service`, and makes a runservice token, which it puts in the `OBS_TOKEN` secret with `gh`. Each step is safe to
run again. Only this script uses the password; nothing after it needs it. A new app's package
needs `sh packaging/obs/setup.sh packages` once, after its folder is merged, and so does a change
to `packaging/obs/_service`; then running the
workflow by hand sends it. Until the first run of the OBS workflow puts the tars on the `obs` release,
each package's service fails to find its tar.
