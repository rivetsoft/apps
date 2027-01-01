# Rivetsoft on Fedora

Rivetsoft's released apps and the whole desktop come as Fedora packages, built on
[COPR](https://copr.fedorainfracloud.org/), Fedora's build service, which signs them. dnf
installs, updates and removes them like any other package. They're built for Fedora's current
release and for Rawhide, its development branch, on x86_64 and aarch64.

## Add the repository

```sh
sudo dnf copr enable ulinaaron/rivetsoft
sudo dnf install rivetsoft-desktop
```

or just the apps you want (`sudo dnf install rivet-files rivet-notes`). Updates come with the
rest of the system's, through `sudo dnf upgrade` or GNOME Software.

## The whole desktop

`rivetsoft-desktop` (which `dnf install rivet-desktop` also finds, the Arch name) brings Softcore,
Rivet Shell, Rivet Greeter with greetd, Rivet Lockbox, Rivetsoft's released apps, Rivetsoft's wallpapers,
the Noto fonts Rivetsoft's look is drawn in and the desktop portal. PipeWire, NetworkManager, Bluetooth,
power profiles and Xwayland's satellite are recommended, so dnf installs them too unless told
not to (`--setopt=install_weak_deps=False`); `dnf repoquery --recommends --suggests rivetsoft-desktop`
lists them and the rest.

It adds Rivetsoft to the login screen's list of sessions
(`/usr/share/wayland-sessions/rivetsoft.desktop`) and makes Rivetsoft's apps the default for
what they open in the Rivetsoft desktop, as on Arch ([arch.md](arch.md#the-whole-desktop)).

To sign in with Rivet Greeter, give greetd Rivetsoft's settings (this replaces
`/etc/greetd/config.toml`) and make greetd your login screen in place of GDM or SDDM:

```sh
sudo cp /usr/share/rivetsoft-desktop/greetd.toml /etc/greetd/config.toml
sudo systemctl enable --force greetd.service
```

It shows at the next restart. Or keep your login screen and pick Rivetsoft in its sessions.
Fedora's greetd runs the login screen as the `greetd` account (Arch's is `greeter`), and the
settings above already say so.

### Unlocking Rivet Lockbox at login

Rivet Lockbox's PAM module is in `/usr/lib64/security`. Fedora keeps greetd's PAM file in
`/usr/lib/pam.d/greetd`; a copy in `/etc/pam.d` takes its place, so copy it there and add
Lockbox's lines to the end:

```sh
sudo cp /usr/lib/pam.d/greetd /etc/pam.d/greetd
printf '%s\n' '-auth      optional  pam_rivet_lockbox.so' '-session   optional  pam_rivet_lockbox.so' '-password  optional  pam_rivet_lockbox.so' | sudo tee -a /etc/pam.d/greetd
```

Changing your password with `passwd` changes the keyring's password too when `/etc/pam.d/passwd` has the
`-password` line too. The leading `-` makes a missing module harmless ([keyring.md](keyring.md)).

## Rivet Manager and the packages

Apps from these packages are the system's: Rivet Manager and rivetctl list them as installed
from your system's packages, and leave their updates to dnf. On the Alpha or Edge channel, which
the packages don't follow, they offer that channel's newer version, installed in your home folder
in front of the package's. When Rivet Manager's own copy is in front of a package's on the Stable
channel, it stops updating that copy and says so; remove it to use the package's.

## Build it yourself

The specs are in [packaging/fedora](../packaging/fedora), one folder per package. Each builds
the app from GitHub's source archive of its release tag, checked against the sha256 in the
`sources` file beside it, with every crate it needs vendored into the source RPM, so the build
itself is offline. In the `apps` folder, with `rpm-build`, `cargo` and `xz`:

```sh
utilities/rivet-dev fedora-srpm packaging/fedora/rivet-notes/rivet-notes.spec dist/fedora
sudo dnf builddep dist/fedora/rivet-notes-*.src.rpm
rpmbuild --rebuild dist/fedora/rivet-notes-*.src.rpm
```

`mock -r fedora-45-x86_64 dist/fedora/rivet-notes-*.src.rpm` builds it in a clean chroot instead,
as COPR does.

## Keeping them up to date

The specs for the apps are written by `utilities/rivet-dev fedora-spec` from
`utilities/lib/fedora.sh`, each app's `[package.metadata.rivet]` (its words and `system-deps`)
and its last release tag: change them there, not by hand. After an app's release:

```sh
utilities/rivet-dev fedora-spec notes
```

and `utilities/rivet-dev deb-source notes` for the Debian and Ubuntu packages, and open a pull
request with the result. The same specs build the openSUSE Tumbleweed packages on OBS, with
what differs there behind `%if 0%{?suse_version}` ([obs.md](obs.md)). The Fedora packages workflow (`fedora.yml`) parses
every spec, builds the source RPMs of the ones that changed and installs the quick ones in a
clean Fedora; once merged, it asks COPR to build each package whose folder changed. An app with
no release yet gets a spec at its next version, which waits for that tag.

`rivetsoft-desktop` and `rivet-wallpapers` are written by hand, from the files in
`packaging/arch`. `utilities/rivet-dev fedora-check` fails when `rivetsoft-desktop` doesn't
require every released app, or requires one that's held: change its list and raise `Version`.

### COPR's side

The COPR project (`ulinaaron/rivetsoft`, or the one in the `COPR_PROJECT` repository variable)
has one package per folder in `packaging/fedora`, each built with the "make srpm" method from
this repository: COPR runs `.copr/Makefile` with the spec's path, which runs
`utilities/rivet-dev fedora-srpm`. The workflow starts those builds with the `COPR_CONFIG`
secret, a COPR API token's `~/.config/copr` file, and first adds any package COPR doesn't have
yet and puts back the settings of the ones it does, so a new folder needs nothing done in COPR.
