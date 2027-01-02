# Changelog

## 0.5.1

- **Next steps.** `rivet-build new` ends with `rivet-build shot` and `rivet-build check`, which it used to give as `utilities/rivet-dev` commands.

## 0.5.0

- `rivet-build check` is the one command to run before a push: besides the metadata and check-app's rules, it checks the format of changed files, wants a changelog fragment when `src/` changed, checks every language has every word, runs clippy for the app (`--fast` skips it) and, with `--shots`, draws the app's pictures again and compares them. It prints one list of findings, each with its fix, and the same list as JSON with `--json`.
- **Rivet CLI is now Rivet Build.** Its program is `rivet-build`, so the commands are `rivet-build check`, `rivet-build release` and so on. Update an installed Rivet CLI and it becomes this one. The `rivet` command keeps working for now and reminds you of the new name. Rivet Manager and Rivet Manager TUI list it under Utilities.

## 0.4.0

- `rivet bundle` no longer makes a Flatpak, and `flatpak-sources` is gone: Rivetsoft doesn't ship Flatpaks anymore.
- New `fedora-spec`, `fedora-srpm`, `fedora-check`, `deb-source`, `deb-check` and `obs-source` commands, for building the Fedora, Debian, Ubuntu and openSUSE packages.

## 0.3.1

- `rivet catalog` and `rivet check` fail when Rivet Manager's or rivetctl's own `min-client` names itself, which no older copy could ever update to.
- **Rivetsoft apps.** The help line now says what the command makes by that name.

## 0.3.0

`rivet yank` withdraws a bad release, and `rivet prune-releases` clears out old downloads. Still early.

- `rivet prune-releases` removes old releases' downloads, and `rivet yank` withdraws a release so it's never offered.
- `rivet plugin pack` run inside the plugin's own folder no longer fails now and then with "file changed as we read it".

## 0.2.0

Packs your plugins, lists the apps and polices our own wording. Still early.

- `rivet copy sync` writes each app's summaries, README lead, listings and the website's export from its copy block in Cargo.toml, and `rivet check-copy` fails when one drifts or breaks a words rule (docs/copy.md).
- **`rivet plugin pack` gets a Rivet Shell plugin ready to share.** It packs the plugin's folder as `ID-VERSION.tar.gz`, checks it the way the shell will (`version=` and `exec=` in its plugin.conf, no links out of the folder), and prints its SHA-256 and the release to add to its listing in rivetsoft/plugins.
- On FreeBSD, `rivet doctor` finds PAM, PDFium and the file-type database where FreeBSD keeps them and gives `sudo pkg install …` for what's missing, and `rivet pdfium` says to install the system's PDFium instead of downloading Linux's.
- **`rivet catalog` makes the list of apps Rivet Manager and rivetctl fetch.** It writes it from each app's metadata, checks the built-in copy against it (`--check`), and writes the published one with the apps' icons (`--publish DIR`).
- **`rivet plugin pack` packs plugins for the apps too.** A plugin for Rivet Notes, Edit, Files or Softcore's cursors (with `program=`, or only templates, formatters or cursor themes) packs the same way a Rivet Shell plugin does. The archive's SHA-256 now also lands beside it as `ID-VERSION.tar.gz.sha256`, and a plugin.conf whose `id=` doesn't match its folder is refused.

## 0.1.0

The command we make Rivet apps with, now yours to try. It's early: outside this repository, `dev`, `check`, `doctor`, `manifest` and `release APP --dry-run` work so far.

- First version: the `rivet` command for Rivet apps. `rivet new`, `dev`, `check`, `shot`, `bundle` and `release` work on an app from the `[package.metadata.rivet]` in its Cargo.toml, `rivet doctor` lists what this computer is missing to build and release them, and every `rivet-dev` command runs as `rivet COMMAND`.

