# Releasing

How a Rivet app gets from its changelog to a download in Rivet Manager and on the website. Each
app is released on its own, with its own version, changelog and tags, from this one repository.
Softcore, the compositor, is released from here too, with a few differences: see
[Softcore](#softcore) below.

The commands below are `rivet-build`'s ([cli.md](cli.md)): install it with `cargo install
--locked --path apps/rivet-build`. Each one runs the same script `utilities/rivet-dev`, its old
name, does, so `utilities/rivet-dev bump notes` and the rest still work. Each app's names, channel and tags are in
the `[package.metadata.rivet]` of its Cargo.toml, and what happens after a release here is in
`rivet.toml` (`rivet-build release targets` lists it).

## What a release is

| Thing | Rivet Files | Every other app (Notes here) |
| --- | --- | --- |
| Tag | `v0.10.0` | `rivet-notes-v0.4.1` |
| GitHub release | "Rivet Files 0.10.0", the repository's latest | "Rivet Notes 0.4.1", never the latest |
| Portable build | `rivet-files-0.10.0-x86_64-linux.tar.gz` | `rivet-notes-0.4.1-x86_64-linux.tar.gz` |
| AppImage | `Rivet_Files-0.10.0-x86_64.AppImage` | `Rivet_Notes-0.4.1-x86_64.AppImage` |
| Checksums | a `.sha256` beside each file | the same |
| Signatures | a `.sha256.sig` beside each `.sha256`, added by the workflow's signing job once `RIVET_RELEASE_SIGNING_KEY` is set (docs/signed-downloads.md) | the same |
| Source | GitHub's "Source code" archives at the tag | the same |
| Notes | the README's first screenshot, the version's section of `CHANGELOG.md`, how to install, then the "Follow along" line with Rivetsoft's Discord, Bluesky, X and YouTube (`release_follow` in `apps.sh`) | the same |

Notes, Edit, Terminal, Reader, Greeter, Rivet Manager, rivet-tui and Files are full releases. The rest are pre-releases, which Rivet
Manager badges "Alpha" and the website calls alpha: `STABLE` in
[`utilities/lib/apps.sh`](../utilities/lib/apps.sh) decides. [stability.md](stability.md) is
the bar an app meets to become stable, and how to promote it.

The portable build is the program linked for glibc 2.31, with its desktop file, icon, README,
changelog, licenses and an `install.sh`. **Rivet Manager installs from it**, so its contract is:

- releases in `rivetsoft/apps`, read from GitHub's releases list, where drafts don't show;
- the tag is the app's prefix and a version (`rivet-notes-v` + `0.4.1`);
- an asset named `<dist>-<version>-<arch>-linux.tar.gz` and the same name with `.sha256`
  (`-x86_64-freebsd.tar.gz` on FreeBSD: [FreeBSD (alpha)](#freebsd-alpha));
- an `install.sh` inside that puts the program in `~/.local/bin`;
- the program answers `--version` with the release's version.

Rivet Reader's archive also carries PDFium, the library it draws PDFs with, in
`lib/rivet-reader/` with its licenses, and its AppImage carries it in `usr/lib/rivet-reader/`
(`BUNDLE=pdfium`; `utilities/lib/pdfium.sh` fetches the pinned build). A build from source, by
rivet-tui or Rivet Manager, downloads the same build (`utilities/lib/install-app.sh`).

Rivet Cinema's downloads carry no libmpv: it opens the system's when it starts (`mpv-libs` on
Fedora, `libmpv2` on Debian and Ubuntu 24.04 and later, `libmpv1` on Ubuntu 22.04, `mpv` on Arch,
whose package depends on it). Without it the window opens and says what to install, and Rivet
Manager's and rivet-tui's Doctor give the command for the system. PDFium is one library with
no dependencies of its own; libmpv brings FFmpeg, libass, libplacebo and the system's video
drivers with it, and each system builds it with its own codecs and licenses, so it isn't
bundled ([the app's README](../apps/rivet-cinema/README.md#license-and-libmpv)).

Every name comes from the table in `utilities/lib/apps.sh`. Rivet Manager and rivet-tui read the
same names from the catalog of apps ([catalog.md](catalog.md)), which `rivet-build catalog` makes from
each app's `[package.metadata.rivet]`, and the test `every_released_app_is_known` fails when an
app is in one and not the other. Rivet Manager also finds apps the catalog doesn't name from
their tags, but only when the program is named like the tag (`rivet-clock`), and with no words
or icon, so add every new app to both.

## FreeBSD (alpha)

Releases carry a FreeBSD build beside the Linux ones: `<dist>-<version>-x86_64-freebsd.tar.gz`
and its `.sha256`, the names Rivet Manager and rivet-tui on FreeBSD look for. It's the archive
alone (no AppImage), with the same `install.sh`, built on FreeBSD 15 with nothing
bundled: Rivet Reader and Rivet Cinema use FreeBSD's `pdfium` and `mpv` packages.

The Release workflow's `freebsd` job makes it after the draft, in a FreeBSD VM
(`utilities/lib/freebsd-release.sh`, which also installs it there and asks its version), adds it
to the draft and puts how to install it in the notes (`freebsd-attach.sh`). A release run by hand
(a rehearsal) keeps it with the run. When the job fails, the Linux release is unaffected:
`rivet-build release live` says the FreeBSD download is missing and publishes without it, and rerunning
the job adds it to the release, published or not. Until then, Rivet Manager on FreeBSD keeps
offering the last version that had one.

A release that went out without one (every release before the FreeBSD downloads, or one whose job
failed for good) gets it by a backfill: Actions → Release → Run workflow, with *backfill* set to
`latest` (each app's newest published release that has no FreeBSD download yet) or to tags
separated by spaces, and *app* left empty. Each is built from the release's own tag, with the
release scripts of the branch the workflow runs from, and added to the release with its section in
the notes. No tag or version is made. `utilities/lib/freebsd-backfill.sh` lists what it would build.

An app with `freebsd = false` in its Cargo.toml's release table (`NO_FREEBSD=1` in
`utilities/lib/apps.sh`, which a test holds to it) has none, and so does one whose `runs-on`
leaves out FreeBSD: Rivet Recap (it doesn't build there) and Rivet
Greeter (its setup doesn't find FreeBSD's greetd). Softcore has one from after 0.8.0, installed
for everyone by its own `install.sh` like its Linux download; Rivet Manager and rivet-tui on
FreeBSD install it without its login-screen entry (`session::supported`). Edge builds are Linux only, and so is a
release made on your own computer (`release --publish`).

## Rivet Manager under its old name

Rivet Manager was Rivet Welcome until it was renamed, and a Rivet Welcome already installed only
looks for `rivet-welcome-v` tags. So each Rivet Manager release, and each edge build, makes a
second one under the old name (`OLD_NAME=rivet-welcome` in `utilities/lib/apps.sh`): a
`rivet-welcome-vX.Y.Z` release, never the latest and a pre-release while Rivet Manager's are, holding only
`rivet-welcome-X.Y.Z-<arch>-linux.tar.gz` and its `.sha256`. Inside is Rivet Manager's program and
`install.sh`; once it's installed, `rivet-welcome` in `~/.local/bin` is a link to `rivet-manager`, so
the Rivet Welcome that installed it finds the version it asked for. `release-app.sh` makes it
beside the draft and `live` publishes it with the release; the Release workflow passes over
the tag. `rivet-build welcome-e2e` checks the whole path, starting from the last released Rivet
Welcome.

Rivet Manager TUI was rivetctl and Rivet Build was Rivet CLI, and they're kept updating the same
way (`OLD_NAME=rivetctl` and `OLD_NAME=rivet-cli`): each release also makes a `rivetctl-vX.Y.Z` or
`rivet-cli-vX.Y.Z` one holding the archive under the old name, which an installed rivetctl, or a
Rivet Manager from before the rename, takes as the update. Their `install.sh` leaves the old
command (`OLD_BIN`: `rivetctl`, `rivet`) as a link to the new program where the old program was,
and never touches a `rivet` that is something else. No pattern of the Release workflow matches
`rivetctl-v`, and it passes over `rivet-cli-v`. The old releases under those tags stay where they are.

The Linux packages take the new names with the first release under them, when `[rivet]` carries
`rivet-tui` and `rivet-build` in place of `rivetctl` and `rivet-cli`. Change the names in
`rivet-desktop`'s and `rivetsoft-desktop`'s depends and in `crates/rivet-computer/image/contents`
then: until they're changed, the computer image's build stops, since `[rivet]` no longer has a
package by the old name.

## Softcore

Softcore goes through the same steps (`bump softcore`, `ship softcore`, `live softcore`), and
`utilities/lib/apps.sh` marks it `COMPOSITOR=1`, which changes these:

| Thing | Softcore |
| --- | --- |
| Tag | `softcore-v0.2.0`, the names its 0.1.0 release used in rivetsoft/softcore |
| GitHub release | "Softcore 0.2.0", a pre-release, never the latest |
| Download | `softcore-0.2.0-x86_64-linux.tar.gz` and its `.sha256`: no AppImage, since the login screen starts it |
| Built | by `utilities/lib/release-softcore.sh`, in the Release workflow's `softcore` job on Ubuntu 24.04 (glibc 2.39: the compositor's libraries are too new for the apps' 2.31), with libdisplay-info 0.3.0 linked into the program |
| Inside | the program, its `install.sh` (installs for everyone with sudo), README, changelog, manual and licenses |
| Arch package | `softcore` in the rivet repository, built from the tag's source against the system's libdisplay-info, with what `softcore install --system` writes placed in `/usr` ([arch.md](arch.md)) |

Rivet Manager and rivet-tui don't run its `install.sh`: they put the program in `~/.local/bin`
and add it to the login screen (`Kind::Compositor` in `crates/rivet-install`). It gets no
edge builds, `release-all` passes over it (it can't be built on a
newer distribution), and `release softcore` on a computer stops when the program needs a newer
glibc than 2.39. A pull request that changes the workflow, `release-softcore.sh` or Softcore's
`install.sh` rehearses its release.

Softcore 0.1.0 was released from rivetsoft/softcore before Softcore moved here (December 2026);
every later version is released here.

## Rivet Greeter

Rivet Greeter is a login screen: greetd runs it as its own user, which can't reach anyone's
`~/.local/bin`, and it needs `/var/lib/rivet-greeter` made as root. So it's installed for
everyone, and `utilities/lib/apps.sh` marks it `SYSTEM=1` (`system = true` in its Cargo.toml's
release table), which changes these:

| Thing | Rivet Greeter |
| --- | --- |
| Download | `rivet-greeter-0.2.0-x86_64-linux.tar.gz` and its `.sha256`: no AppImage, since greetd starts it and it needs root to set up |
| Inside | the program, its own `install.sh` (`apps/rivet-greeter/install.sh`: the program in `/usr/local/bin` with sudo, then `rivet-greeter --setup`; `--uninstall` takes it away), README, changelog and licenses |
| Edge builds | none (`edge_ok`, and `except` on the edge target in `rivet.toml`) |
| Rivet Manager and rivet-tui | know it (`system: true` in the catalog) but never list or install it; rivet-tui says how to install it when it's named |
| Arch package | `rivet-greeter` in the rivet repository: the program in `/usr/bin`, and `/var/lib/rivet-greeter` made by systemd-tmpfiles as `--setup` makes it. greetd's settings stay the person's: pacman prints the lines ([arch.md](arch.md)) |

The Release workflow runs its `install.sh` and `--uninstall` on the runner, as root, in place of
the per-person install and the AppImage check. Editing greetd's settings stays with the person:
`--setup` prints the lines.

## Releasing an app

1. **As you work**, add each change's notes as a fragment, `changes/<short-name>.md` in the app's
   folder (see [AGENTS.md](../AGENTS.md)). `rivet-build release changelog notes` shows the notes so far, and
   `rivet-build release notes --dry-run` the whole release from where it stands, changing nothing.
2. **Choose the version.** `rivet apps` shows each app's version, last tag and the
   changes since. Before 1.0: `minor` for something new a person can do, `patch` for fixes and
   small changes. A first release keeps the version in `Cargo.toml` (usually `0.1.0`).
3. **Bump in a pull request.** On a branch, `rivet-build release bump notes patch` (or `minor`,
   `major`, `X.Y.Z`) sets the version in `Cargo.toml` and `Cargo.lock`, turns `## Unreleased` and
   the fragments into `## 0.4.1`, deletes the fragments and commits "Release Rivet Notes 0.4.1". Several apps can be bumped in one pull
   request. CI checks it; merge it.
4. **Ship.** On `main`, up to date with GitHub: `rivet-build release ship notes` (several apps, or
   `all` for every app whose version isn't tagged yet; `--dry-run` first to see the list). It
   checks the changelog has the version's section, tags the commit and pushes the tag.
5. **GitHub builds it.** The tag starts [the Release workflow](../.github/workflows/release.yml)
   on Ubuntu 22.04. It checks the tag matches `Cargo.toml` and is on `main`, runs
   `rivet-build release build notes` (the same build as on a computer), then does what Rivet
   Manager will do: checks the sums, unpacks the portable build, runs its `install.sh` into a
   throwaway home and asks the program its version, and runs the AppImage. Then it makes a
   **draft** release with the files and the notes. `gh run list --workflow release.yml` follows it.
6. **Look at the draft** on the releases page: the notes, the four files, and the FreeBSD
   archive and its sum once the workflow's `freebsd` job adds them. Nothing outside sees it
   yet.
7. **Go live.** `rivet-build release live notes` (or `all`) publishes each draft for the version
   on `main`. Wait for the [FreeBSD download](#freebsd-alpha) first: a draft with it has six files. Rivet Files becomes the latest release, and the others are pre-releases or full
   releases as `apps.sh` says. Then it starts the website's rebuild
   (`gh workflow run deploy.yml -R rivetsoft/rivetsoft.github.io`). The website also rebuilds
   every hour. Publishing as a person, rather than by the workflow, is what starts the Arch repository
   workflow and Rivet Files' AUR-recipe workflow, which only run when a release is
   published.

Rivet Manager offers the update at its next check (at sign-in and every few hours, or Check for
Updates).

8. **Arch packages.** Publishing starts [the Arch repository workflow](../.github/workflows/arch.yml),
   which builds the new version, signs it and puts it in the `rivet` pacman repository on the
   `arch` release; people who added it get it with their next `sudo pacman -Syu`. Check the run
   under Actions → Arch repository: a failed run leaves the repository on the versions before. Then `rivet-build arch-pkgbuild notes` points the app's PKGBUILD in
   `packaging/arch` at the new tag; commit it in a pull request. [arch.md](arch.md) has the rest.

### A rehearsal

Actions → Release → Run workflow, with an app's name, builds that app's downloads from the branch
chosen and keeps them as the run's artifacts. No tag, no release. On a computer,
`rivet-build release build notes` builds the same files in `dist/` (and tags locally; delete
the tag with `git tag -d` if you don't ship it).

### When something goes wrong

- **The build failed**: fix it on `main` in a pull request, then delete the tag
  (`git push origin :refs/tags/rivet-notes-v0.4.1 && git tag -d rivet-notes-v0.4.1`), and ship
  again. A tag nobody has published yet can move; a published one never does. Bump instead.
- **The draft is wrong** (notes, files): delete the draft on GitHub, fix, and ship again as above.
- **Already published and wrong**: release the next patch version.

### Without GitHub Actions

`rivet-build release build notes --publish` builds on your computer, tags, pushes and publishes
in one go, and `release-all` walks through every app the same way. They make the same files with
the same names; prefer the workflow, which builds every release on the same system.

## Edge builds

An edge build is an app as it is on `main`, for people who want the newest code every day
through Rivet Manager's Edge channel (Settings → Versions → Edge). It isn't a release: no
version is bumped, nothing goes in the changelog, and the website never lists it.

| Thing | An edge build of Rivet Notes |
| --- | --- |
| Version | `0.4.3-edge.20261127.gabc1234`: the next patch version, the commit's day (UTC) and the commit. `--version` says it, so you can tell exactly which build is installed. |
| Where | One rolling GitHub pre-release per app, tagged `rivet-notes-edge` (`rivet-files-edge` for Files), never the latest. Each build replaces the last one's files. |
| Files | The portable archive and the AppImage with their `.sha256`, named like a release's: `rivet-notes-0.4.3-edge.20261127.gabc1234-x86_64-linux.tar.gz`. |
| Notes | The commit, the day, and the app's unreleased notes (`rivet-build changes`). |

[The Edge builds workflow](../.github/workflows/edge.yml) runs every night at 07:23 UTC. It
builds each app whose folder, crates, `Cargo.toml` or `Cargo.lock` changed since its last edge
build (`rivet-build edge-changed` lists them), with the same release scripts and checks
as the Release workflow, then publishes it. Actions → Edge builds → Run workflow builds the apps
named, or every changed app, at once.

On a computer, `rivet-build release edge notes` builds the same files in `dist/edge/` without
touching your branch (it works in a throwaway worktree), and `--publish` puts them in
`rivet-notes-edge`.

Edge tags have no `-v` in them, which keeps them out of everything that reads releases by
`PREFIX` + version: the Release workflow, the AUR workflow, the website, and
Rivet Welcome 0.4.0 and older (which never offer an edge build). Later versions look for
`DIST-edge` by name, take the version from the archive's name, and tell edge builds apart by
commit. When someone goes back from Edge to Stable or Alpha, the release replaces the
edge build, though its number is lower.

## Old releases' downloads

Old builds don't get fixes, so they don't stay downloadable for ever. A release loses its
downloads (the AppImage, the archives, their checksums and every other attached file) only when it
is **both** published more than 6 months ago **and** not among its app's 6 newest versions. The
tag, GitHub's source archives and the release notes stay, and the notes get one line saying the
downloads are gone, with a link to the app's current release.

Never touched, however old:

- each app's current release on each channel, and the one before it (what Rivet Manager and
  rivet-tui go back to);
- the `rivet-welcome-v*` bridge releases;
- the rolling releases: `catalog`, `arch` and every `*-edge`;
- any release the catalog, an Arch PKGBUILD or an AUR PKGBUILD points at.

It stops before removing anything when GitHub's list of releases or a recipe can't be read, when
a recipe points at a release the list doesn't have, or when an app's tag prefix could take
another's tags; and it reads each release again just before, leaving it alone if it changed. A
list that misses releases only ever keeps more.

[The Prune old releases workflow](../.github/workflows/prune-releases.yml) runs on the first of
each month, listing what it will remove before it does. Run by hand (Actions → Prune old releases)
it only lists, unless "dry run" is unticked. On a computer, `rivet-build prune-releases --dry-run` shows
the same list and changes nothing.

## Pulling a release

When a released version has a bug or security hole bad enough that nobody should install it,
release the fix first, then:

    rivet-build yank notes 0.4.1              # fixed in the newest release; --fixed X names another
    rivet-build yank notes 0.4.1 --dry-run    # says what it would do

It puts "Don't use this release: a problem in it is fixed in X" at the top of the release's notes at once, adds the
version to `yanked` in the app's `[package.metadata.rivet.release]` and writes the catalog. Commit
those in a pull request: once it's merged and the catalog is published, Rivet Manager and rivet-tui
never offer or install that version ([catalog.md](catalog.md)). Ones from before `yanked` pass over
it, but they offer the newest release, which is the fix or later. Someone who has the pulled
version is offered the newest good one on their own channel and told theirs was withdrawn, even
when that one is older (a full release pulled while its fix is still a pre-release). Arch packages are built from the
app's PKGBUILD, so move that on too (`rivet-build arch-pkgbuild notes`).

## Holding an app back

An app that is built and listed but not ready to go out has `HOLD=1` on its line in
`app_select` (`utilities/lib/apps.sh`). Rivet Mail, Rivet Contacts, Rivet Bookmarks, Rivet Recap
and Riveting are held this way.

- `rivet-build release build mail` and `rivet-build release bump mail` refuse it, saying it's held and
  that removing `HOLD=1` from its line releases it. There's no flag around this: releasing a
  held app takes that one-line change.
- `release-all` (`--only` included), `ship` and `live` pass over it, and say so.
- Rivet Manager knows it (`held: true` in the catalog, from `held = true` in its Cargo.toml) but never offers it, even when a
  release of it turns up. Its test `every_released_app_is_known` checks that the apps held
  there are the ones with `HOLD=1`. One a person installed before it was held stays in their
  list, with nothing offered, so they can still remove it.
- CI still builds its portable release, so it keeps building the way a release would.
- It gets no edge build: `edge-changed` leaves it out, `rivet-build release edge mail` refuses, and
  the Edge builds workflow fails if one is asked for. An app that should have edge builds while
  it's held also has `EDGE_WHILE_HELD=1` on its line, and `edge-while-held = true` in its
  Cargo.toml (the catalog's `edge_while_held`); Rivet Manager and rivet-tui then list it to people on the Edge channel only, and
  it still gets no release, alpha or stable, and no place on the website. No app is on edge
  while held now; Rivet Long Shot, Rivet Reader and Rivet Cinema were, before their first
  releases.

To let it go out, remove `HOLD=1` from `apps.sh` and `held = true` from its Cargo.toml in the
same pull request, and run `rivet-build catalog`. Once it's merged, the catalog workflow publishes the
change, and Rivet Manager and rivet-tui offer it at their next check, with no release of their own.

## Adding a new app to the releases

1. Give it `data/<dist>.desktop`, `data/<dist>.svg` (its Retro icon) and `data/<dist>-modern.svg`
   (its Modern icon, the one packages ship), a `CHANGELOG.md` with `## Unreleased`,
   and `--version` and `--install-desktop-entry` options (as the other apps have).
2. Add it to `ALL_APPS` and `app_select` in `utilities/lib/apps.sh`, with `HOLD=1` until it's
   ready to go out (see above), and to the CI's portable-release list (`PORTABLE` in ci.yml, slowest
   to build first). `utilities/lib/portable-check.sh APP` runs that check on your computer.
3. Add it to `order` in rivet.toml's `[catalog]` and run `rivet-build catalog` ([catalog.md](catalog.md)).
   Rivet Manager and rivet-tui list it, with its name, words and icon, once the catalog workflow
   has published it from main.
4. Add it to the website's `src/data/apps.ts` in rivetsoft/rivetsoft.github.io.
