# Rivet Build

`rivet-build` (Rivet Build, apps/rivet-build) is the command for Rivetsoft's apps: it makes a new app, runs it, checks it
against the shared crates, draws its pictures, bundles it and releases it. It works on a **Rivet
app project**, a Cargo package with a `[package.metadata.rivet]` table, and on a **workspace** of
them with a `rivet.toml` at the top. This repository is the workspace, and it's the main case:
Rivetsoft Apps is one big monorepo. A repository holding one app of its own, an outside developer's, is the
special case.

`utilities/rivet-dev` was the entry point before. Every one of its commands is a `rivet-build` command
too, with the same name and options, and in this first version `rivet-build` runs most of them through
`utilities/rivet-dev`, so they behave exactly as they did. The scripts move into Rust one command
at a time (see [What comes next](#what-comes-next)).

## Installing it

```sh
cargo install --locked --path apps/rivet-build     # ~/.cargo/bin/rivet-build
utilities/rivet-dev link build --user            # or ~/.local/bin/rivet-build, a link to this folder's build
cargo run -q -p rivet-build -- help                # or without installing it
```

`rivet-build` finds its workspace from the folder it runs in (or `RIVET_ROOT`): the nearest `rivet.toml`
above it, else the nearest Cargo.toml with `[package.metadata.rivet]`.

**It was `rivet`.** Rivet Build was Rivet CLI until 0.5.0, and its program `rivet`. Where it was
installed under that name, `rivet` is left as a link to `rivet-build`, so scripts keep working, and
says the new name on standard error each time it's run that way; the link goes in a later release.
Rivet Manager and Rivet Manager TUI find an installed Rivet CLI and update it into Rivet Build, and
each release also makes one under the old `rivet-cli-v` tag, for an installer from before the rename.
Rivet Files' command was `rivet` too, until it became `rivet-files`: a `~/.local/bin/rivet` that is
Rivet Files (`rivet --version` says `Rivet Files …`), or anything else that doesn't say `rivet` and
a version, is never replaced by the link or removed with Rivet Build.

## Commands

In a workspace a command names the app (`rivet-build release notes`), or takes the app whose folder it's
run in. In a repository of one app, the name is left out.

| Command | What it does |
| --- | --- |
| `rivet-build new NAME --line "…" [--kind gui]` | A new app in `apps/` from the shared crates, with its metadata, held back from release. It passes `rivet-build check` as made. Only `gui` has a template so far. |
| `rivet-build dev [APP] [--release] [-- ARGS]` | `cargo run` for the app's program. |
| `rivet-build check [APP… \| all] [--fast] [--shots] [--json] [--skip STEP,…] [--base REF] [--strict]` | Everything to run before a push, as one list of findings, each with its file, line and fix ([The steps of `rivet-build check`](#the-steps-of-rivet-build-check)). `--json` prints the same list as JSON; every run also writes it to `target/rivet-check/findings.json`. |
| `rivet-build shot APP [OUT.png] [VAR=VALUE…] [-- ARGS]` | One picture at 1280x800 with sample data in a throwaway home folder, or with no `OUT.png` the app's README pictures from its scenes. `rivet-build shot readme` makes the main README's. |
| `rivet-build bundle APP [--format F] [--platform P] [--dry-run]` | A bundle on this computer: an AppImage by default (see [Bundles](#bundles-and-platforms)). |
| `rivet-build release APP --dry-run` | What releasing the app would do from where it is: its version, last tag, downloads, each step with the command for it, the workspace's targets, and the notes. Changes nothing. |
| `rivet-build release bump\|changelog\|ship\|live\|build\|all\|edge APP` | The release steps, as in [releasing.md](releasing.md). |
| `rivet-build release targets` | What runs after a release in this workspace. |
| `rivet-build doctor [APP]` | What this computer has and is missing: the tools (Rust, git, squashfs-tools, Zig, gh) and each app's system libraries (PDFium, mpv, the compositor's), with the install command for this distribution. |
| `rivet-build catalog [--check \| --publish DIR]` | The catalog of apps Rivet Manager and rivet-tui fetch ([catalog.md](catalog.md)), from every app's metadata and `[catalog]`: writes the built-in copy `crates/rivet-install/catalog.json`, checks it (`--check`), or writes the published catalog, stamped with the time and commit, and the apps' icons into `DIR`. |
| `rivet-build manifest [APP] [--sh]` | What rivet-build knows about the apps; `--sh` prints one app's as the release scripts' variables. |
| `rivet-build plugin pack [DIR] [--download URL] [--min-version VERSION]` | A plugin's folder (`DIR`, or this one) as `ID-VERSION.tar.gz` in the current folder, holding the folder `ID/`, with its SHA-256 in `ID-VERSION.tar.gz.sha256` beside it (docs/extensions.md, Packages): the id is the folder's name, and `id=` in its `plugin.conf` must be the same when it's there; the version is `version=`. It needs `exec=` (Rivet Shell's), `program=` (the apps') or a template, formatter or cursor theme. Refuses links that reach outside the folder and anything that isn't a file, a folder or a link, as the shell does, and leaves out `.git`. Prints the archive's SHA-256 and the release to put at the top of the listing's `releases` in rivetsoft/plugins (apps/rivet-shell/PLUGINS.md). Needs no workspace. |
| `rivet-build copy sync [APP…]` | Write every summary, README lead and listing from the apps' copy blocks, and the site's export ([copy.md](copy.md)). `rivet-build copy show` and `rivet-build copy get APP FIELD` read them. |
| `rivet-build check-copy [APP…]` | Fail when one of those drifts from its copy block, or the words break a rule in `rivet.toml`'s `[copy]`. `check-app` runs it too. |
| `rivet-build COMMAND` | Any other `rivet-dev` command: `apps`, `changes`, `edge-changed`, `arch-repo`, `welcome-e2e` and the rest. `rivet-build help` lists them. |

## The manifest: `[package.metadata.rivet]`

Each app's Cargo.toml says what it is. Cargo ignores the table; `rivet-build` reads it, and a test
(`cargo test -p rivet-build`) walks every app's and holds it to the release scripts' table in
`utilities/lib/apps.sh` until the scripts read it themselves.

```toml
[package.metadata.rivet]
id = "notes"                      # the name commands take
name = "Rivet Notes"              # the name people see
program = "rivet-notes"           # a program the package builds
kind = "gui"                      # gui, tui, cli, server, compositor or shell-plugin
icon = "rivet-notes"              # data/rivet-notes.svg
desktop = "rivet-notes.desktop"   # in data/, carried by the release
launcher = true                   # installed with an entry in the app launcher
tools = true                      # serves tools to AI assistants, PROGRAM mcp (docs/app-tools.md)
i18n = true                       # its words are translated through rivet-i18n; rivet-build check holds it to that (docs/i18n.md)
aliases = ["rivet-notes"]         # other names commands accept
platforms = ["linux"]             # linux (the default), macos, windows
runs-on = ["linux", "freebsd"]    # where it builds and runs from source, so Manager lists it (the default)
category = "utility"              # listed under Utilities in Manager and rivet-tui, apart from the apps
role = "shell"                    # shell (Open is its settings) or manager (Rivet Manager itself), for the catalog
system-deps = ["xkbcommon"]       # what rivet-build doctor checks for it
keys-exceptions = ["new_window"]  # standard actions on keys of its own (docs/keyboard.md)
screenshots = "notes-screenshots" # the command that makes all its pictures, if one does

[package.metadata.rivet.copy]     # its public words, written everywhere by rivet-build copy sync (docs/copy.md)
headline = "Jot it down before you forget it. Again."
line = "Markdown notes in plain folders any other app can open. …"
short = "Markdown notes in plain folders, with links, tags and todos"
promo = "Markdown and task rollups"   # the promo video's caption, when it has one
pending = false                   # true while its headline waits for a pick

[package.metadata.rivet.release]
channel = "stable"                # stable (full releases), alpha (pre-releases) or unreleased
tag = "rivet-notes-v"             # tags are this and the version
dist = "rivet-notes"              # downloads are rivet-notes-0.5.0-x86_64-linux.tar.gz and so on
held = false                      # held back: release commands refuse it and pass over it
edge-while-held = false           # held, but its nightly edge builds still go out
system = false                    # installed for everyone by its own install.sh (Rivet Greeter): no AppImage or edge builds
bundle = []                       # libraries the release carries (pdfium)
old-name = "rivet-welcome"        # the name it was released under before (Rivet Manager)
old-program = "rivet"             # its program's name before only the program was renamed (Rivet Files)
signed-from = "0.6.0"             # its downloads are signed from this version on (docs/signed-downloads.md)
min-client = { manager = "0.13.0", tui = "0.6.0" }  # the oldest Manager and rivet-tui that can install it (docs/catalog.md)
glibc = "2.33"                    # when the release program needs a newer glibc than 2.31
freebsd = false                   # no FreeBSD download in its releases (yes by default when runs-on has freebsd)

[[package.metadata.rivet.scene]]
out = "docs/screenshots/rivet-calendar-{style}.png"
env = { RIVET_CALENDAR_VIEW = "month" }
styles = "all"
```

### Kinds

Not every app has a window, and each command does what fits the kind:

| Kind | Apps | check | shot | bundle |
| --- | --- | --- | --- | --- |
| `gui` | the windowed apps, Rivet Shell, Rivet Greeter | every rule: shared look, menus, Preferences, the screenshot hook, desktop file and icon | the window draws itself (`--screenshot`) | AppImage (default), binary |
| `tui` | rivet-tui | changelog and README; no window rules | drawn running in Rivet Terminal | AppImage, binary |
| `cli` | Rivet Fetch, the rivet-build command | the same | drawn running in Rivet Terminal | AppImage, binary |
| `server` | Burrow Bubble | the same | skipped, saying so | binary (default) or a container image; no AppImage, desktop file or icon |
| `compositor` | Softcore | as now (report-only) | skipped, saying so | its release archive is built on Ubuntu 24.04 by the Release workflow |
| `shell-plugin` | none yet | metadata only | skipped | none: Rivet Shell loads it |

A `gui` app must build with eframe or rivet-kit, and a `tui`, `cli` or `server` program must not.
Only a `gui` app has a launcher entry. The AppImage of a `tui` or `cli` program carries a hidden
desktop file (an AppImage needs one), as the release scripts make it today.

### Scenes and styles

A scene is one README picture: where it goes, the variables that set the app up for it and, for a
program in a terminal, the arguments it's run with. `styles` draws the scene once per style, with
`{style}` in its name taking each style's word:

- `styles = "all"`: every style rivet-look draws.
- `styles = ["retro"]`: those.
- no `styles`: once, in the desktop's style.

**The styles come from rivet-look**, not from rivet-build or the manifests: rivet-look keeps their words
in `crates/rivet-look/styles` (one a line, held to `Style::ALL` by its test), `rivet.toml` points at
that list, and `rivet-build shot` passes each to the app as `RIVET_STYLE`. A style added to rivet-look is
drawn by every scene with `styles = "all"` without changing any app's metadata.

### The steps of `rivet-build check`

| Step | What | Off with |
| --- | --- | --- |
| `metadata` | `[package.metadata.rivet]`, held to the rules below | `--skip metadata` |
| `app` | `check-app`'s rules (drift from the shared crates) and `check-copy`'s public words; report-only apps and words waiting for a headline are listed and don't fail | `--skip app` |
| `format` | rustfmt, with the repository's `rustfmt.toml`, on the Rust files changed since `--base` (`origin/main`), committed or not | `--skip format` |
| `changelog` | a change to the app's `src/` comes with a fragment in its `changes/` (a new app's `CHANGELOG.md` counts) | `--skip changelog`, for a change nobody would notice |
| `words` | every language has every word, for an app with `i18n = true`: its program answers `RIVET_CHECK_WORDS=1` when it starts through `rivet_app::run` (docs/app-layer.md), else its `every_word_is_translated` test | `--skip words` |
| `clippy` | `cargo clippy -p APP --all-targets -- -D warnings`, as CI runs it; the slow one | `--fast` |
| `shots` | each scene drawn again with `app-shot` and held to its picture in the repository: it fails when more than 0.2% of the pixels changed, and keeps what it drew in `target/rivet-check/shots` | on only with `--shots` |

### What `rivet-build check` holds the metadata to

The id is lowercase; the program is one the package builds; the icon and desktop file are in
`data/`; a `gui` app has both; the kind matches what it builds with; tags end in `-v` (or are `v`,
Rivet Files'); `edge-while-held` is only for a held app; each system dependency is one `rivet-build
doctor` knows; scenes are `.png`, have `{style}` when they have styles, and only terminal programs
take arguments; no two apps share a name; and each release target's workflow exists.

## Bundles and platforms

Apps are built for Linux, and `platforms` lets an app say it's for more. Each platform has its own
bundles, and everything that belongs to one host stays in that platform's part of rivet
(`src/platform.rs`):

| Platform | Bundles | Built so far |
| --- | --- | --- |
| `linux` | `appimage`, `binary`, `tarball`, `image`, `arch` | yes: Zig linking for glibc 2.31, squashfs for AppImages, Arch packaging and signing |
| `macos` | `app`, `dmg` | no: rivet-build says these aren't built yet |
| `windows` | `msi`, `zip` | no: the same |

On Linux, `appimage` and `binary` are built here; `image` builds a server's Dockerfile with podman
or docker; `arch` runs `arch-repo` (it needs makepkg); `tarball` is made with a release, from a
tag (`rivet-build release build`). A release target is for one
platform too (`platform`, Linux when not said), and reaches only apps released there.

## The workspace: `rivet.toml`

```toml
[workspace]
projects = ["apps/*"]                 # every folder in apps/ with a Cargo.toml
repo = "rivetsoft/apps"               # where releases go
utilities = "utilities/rivet-dev"     # where commands not written in Rust yet run
styles = "crates/rivet-look/styles"   # rivet-look's styles

[catalog]                             # what Rivet Manager and rivet-tui fetch (docs/catalog.md)
url = "https://github.com/rivetsoft/apps/releases/download/catalog/catalog.json"
builtin = "crates/rivet-install/catalog.json"
order = ["files", "notes", "…"]       # every released app, in the order they're listed
# min-client = { manager = "0.13.0", tui = "0.6.0" }

[[target]]
name = "arch"
after = "publish"                     # or "nightly"
platform = "linux"
what = "builds, signs and adds it to the rivet pacman repository"
by = "the Arch repository workflow; then rivet-build arch-pkgbuild APP in a pull request"
workflow = "arch.yml"
apps = ["files", "notes", "…"]        # only these; or except = [...]
```

The targets are this repository's **internal release targets**: what happens after an app's
GitHub release, and only here. Ours are the website's rebuild, Rivet Manager's catalog and
channels, the Arch repository and its signing, Rivet Files' AUR recipe, and the
nightly edge builds. They run as they always have (`rivet-build release live`, and the GitHub workflows a
published release starts); `rivet.toml` names them so `rivet-build release APP --dry-run` and `rivet-build
release targets` can say what will happen. A held app gets none, and one on edge while held gets
the edge builds only.

```mermaid
flowchart LR
    subgraph shared["Every app"]
        B["rivet-build release bump"] --> S["rivet-build release ship<br/>tag and push"]
        S --> W["Release workflow<br/>tarball + AppImage, draft"]
        W --> L["rivet-build release live<br/>GitHub release published"]
    end
    L --> T{"rivet.toml targets?"}
    T -- "Rivetsoft's workspace" --> WEB["website rebuild"]
    T -- "Rivetsoft's workspace" --> MAN["Rivet Manager catalog<br/>and channels"]
    T -- "Rivetsoft's workspace" --> ARCH["Arch repository<br/>signed packages"]
    T -- "Rivet Files only" --> AUR["AUR recipe"]
    T -- "an outside project:<br/>none" --> END["done: their own<br/>GitHub release"]
    N["every night"] --> EDGE["edge builds<br/>for the Edge channel"]
```

## Outside Rivetsoft's repository

An outside developer's app is one project in a repository of its own: a Cargo.toml with
`[package.metadata.rivet]` and no `rivet.toml`. Commands take no app name there, and a release ends
at their own GitHub release with a tarball and an AppImage: there are no targets.

The app depends on Rivetsoft's crates straight from this monorepo, as **git dependencies pinned to
each crate's own tag**, so nothing is split out of it:

```toml
[dependencies]
rivet-look = { git = "https://github.com/rivetsoft/apps", tag = "rivet-look-v0.1.0" }
rivet-kit = { git = "https://github.com/rivetsoft/apps", tag = "rivet-kit-v0.1.0" }
rivet-xdg = { git = "https://github.com/rivetsoft/apps", tag = "rivet-xdg-v0.1.0" }
rivet-menu = { git = "https://github.com/rivetsoft/apps", tag = "rivet-menu-v0.1.0" }
```

Cargo finds each crate by name inside the repository. crates.io can come later; nothing here needs
it. Styles for `styles = "all"` come from the `styles` file in the rivet-look checkout Cargo
fetched.

What works outside the repository today: `rivet-build dev`, `rivet-build check` (the metadata), `rivet-build
doctor`, `rivet-build manifest`, `rivet-build release --dry-run` and `rivet-build plugin pack`. The rest say they
need Rivetsoft's workspace for now, until their scripts are in Rust and the crates have tags.

## How it's built

`apps/rivet-build` is one Rust program with no interface crates: serde and toml read the metadata,
and the rest is the standard library. `src/project.rs` is the manifest and the workspace,
`src/release.rs` the release steps and their dry run, `src/platform.rs` the bundles per platform,
`src/shot.rs` the pictures, `src/doctor.rs` the checks of the computer, `src/plugin.rs` packs Rivet
Shell plugins, and `src/forward.rs` hands the other commands to `utilities/rivet-dev`. A test fails
when `rivet-dev` gains a command `rivet-build` doesn't pass on.

## What comes next

These are later pull requests, one at a time:

1. The release scripts read `[package.metadata.rivet]` (through `rivet-build manifest APP --sh`), and
   `app_select`'s table in `utilities/lib/apps.sh` goes; Rivet Manager's catalog test reads the
   manifests too.
2. Commands move from `utilities/lib` into Rust one at a time, starting with `changes`, `bump`,
   `apps` and `app-shot`, then the release and bundle scripts. `utilities/rivet-dev` then forwards to
   `rivet-build` instead of the other way round, and is removed when it's empty.
3. Rivetsoft's crates get version tags (`rivet-look-v0.1.0`, `rivet-kit-v…`, `rivet-xdg-v…`,
   `rivet-menu-v…`), so `rivet-build new` outside this repository makes a project that depends on them by
   tag, and `rivet-build bundle`, `shot` and `release` work there with a plain GitHub release at the end.
4. `rivet-build new --kind tui`, `cli` and `server` templates.
5. macOS and Windows bundles, when an app is released there.
6. A getting-started page on the website, from this one.
