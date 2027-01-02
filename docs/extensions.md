# Plugins for the Rivet apps

**Status: phase 1 built.** The shared crate (`crates/rivet-ext`) and its first apps, Rivet Notes,
Rivet Edit and Rivet Files' right-click menu, are in; Manager, rivet-tui and the shared list are
designed here and still to build (Phases, at the end). Rivet Shell's plugins (`apps/rivet-shell/PLUGINS.md`) keep working as
they are, and the way they join this is below. The shell's own plugin API is versioned apart from
this one, as `shell_api=` beside `api=`: its API 2 (popups, entries in the shell's menus, calls to the
shell) is in PLUGINS.md. `permissions=` is one list for both: the shell's names (`apps`, `launch`,
`pins`, `recent`, `user`, `power`, `keys`; `rivet_ext::manifest::SHELL_PERMISSIONS`) are passed over
here, and the apps' by the shell.

This page is API 1 and everything around it: the manifest, the runtime, the sandbox and
installing. API 2, the extensions API (events, reading and changing the open document, status
bar items, diagnostics, keys for commands), is in docs/extensions-api.md.

Rivet Shell already has plugins: a folder with a `plugin.conf` and a program that speaks JSON
lines. This is the same idea for the rest of the apps, so one plugin format, one list in
rivetsoft/plugins and one install reach Notes, Edit, Files and the shell.

## What we want

- **One kind of plugin for every app.** A plugin is a folder, installed once, that can add to
  several apps: a Markdown plugin can be Notes templates and an Edit formatter at once.
- **Any language.** Python, a shell script, Rust, Go: a plugin is a program, so whatever its author
  already writes.
- **Nothing a plugin does can freeze or crash an app.** It runs in its own process; a call has a
  time limit, and an app's frame never waits on one.
- **The app draws everything.** A plugin says what to show (rows, commands, a template); the app
  draws it with `rivet-look`, so a plugin looks like the app in Retro, Modern and Glass, and can't
  draw outside its place.
- **Plain files.** `plugin.conf` is `key=value` lines, as Rivet Shell's is and as every app's
  settings are. Templates are Markdown files. Nothing is a binary blob you can't read.
- **The person is in charge.** A plugin does nothing until it's turned on. What it can see and
  change is declared, shown and held to by the app.
- **Every app still works alone.** No plugins, no Python, no network: nothing breaks, and what a
  plugin would have added is simply not there.

## What a plugin can add

| Contribution | Line in `plugin.conf` | Notes | Edit | Files | Shell |
| --- | --- | --- | --- | --- | --- |
| Commands | `command.ID=APPS\|Title` | Quick Actions (built) | Quick Actions (built) | Quick Actions, phase 2 | launcher entries, as now |
| Menu items | from commands, `menu.ID=APPS\|Menu\|command-id` | phase 2 | phase 2 | phase 2 | the item's menu, as now |
| Panels | `panel.ID=APPS\|Title` | a card in Peek (built) | a card in the side panel, phase 2 | the Peek pane, phase 2 | the panel item, as now |
| Notes templates | `template.ID=APPS\|Name\|FILE` | New from Template and Insert Template (built) | | | |
| Formatters | `formatter.ID=APPS\|LANGUAGES\|FILTER` | | Format Document and Format on Save (built) | | |
| File actions | `action.ID=APPS\|Title\|TYPES` | | | the right-click menu (built) | |
| File-type handlers | `opens.ID=APPS\|TYPES\|Title` | phase 3 | phase 3: a preview or a read-only view | Peek for a type it can't show, phase 3 | |
| Languages | `language.ID=edit\|Name\|EXTENSIONS\|SERVER` | | a language server for a language Edit doesn't know, phase 2 | | |
| Cursor themes | `cursor.ID=softcore\|Name\|FOLDER` | | | | the pointer, picked on Appearance (built; docs/cursors.md) |
| Theme packs | `theme.ID=*\|Name\|FILE` | every app, phase 2 | every app | every app | every app |
| Settings | `setting.KEY=kind\|Label\|Hint` | Preferences, Plugins (built) | Preferences, Plugins (built) | Preferences, Plugins (built) | Settings, Plugins, as now |

A file action's TYPES are file name extensions (`png,jpg`), `*` for any file, or `folder`; it's
offered when every chosen item fits.

APPS is the apps a contribution is for, by their ids in `[package.metadata.rivet]` (`notes`, `edit`,
`files`), comma-separated. An app shows only what's for it. The ones marked phase 2 and 3 are the
design below; the crate reads the built ones today and an app that doesn't know a kind skips it.

What a plugin can't do: draw its own widgets, open windows of its own inside an app, run code
inside the app's process, or change the app's files and settings. Each of those would make a
plugin able to break the app, look wrong in one of the three styles, or reach what the person
didn't give it. A plugin that needs a window of its own is an app, and can be one: it can open
`rivet-notes FOLDER --note PATH` or any program, as Shell plugins do now.

## The manifest: `plugin.conf`

The same file as a Rivet Shell plugin's, with more keys. A Shell plugin's `plugin.conf` is already
a valid manifest (with nothing for the apps), and a plugin for the apps can be a Shell plugin as
well by having `exec=` too.

```ini
id=readability
name=Readability
description=How easy the open note is to read, its long sentences and the words it leans on
author=Rivetsoft
publisher=rivetsoft
version=1.1.0
license=MIT OR Apache-2.0
homepage=https://github.com/rivetsoft/apps/tree/main/apps/rivet-notes/data/plugins/readability
repository=https://github.com/rivetsoft/apps
icon=icon.svg
screenshot.peek=shots/peek.png|The Readability card in Peek
categories=writing
tags=readability,style
# the versions of each app it runs on; an app not named: any
app.notes=>=0.8.0, <2.0.0
# the plugin API it was written for; 1 when left out
api=1
# the apps' program, from the plugin's folder or on the PATH, with its arguments
program=./readability.py
# a program it needs; without it, Preferences says "Needs Python 3" and it isn't run
requires=python3|Python 3
# what it may see and change (below)
permissions=read
panel.readability=notes|Readability
command.copy-report=notes|Copy Readability Report
```

| Key | What |
| --- | --- |
| `id` | Its id: the folder it's installed as, its key in the settings file, its name in every list. Small letters, digits, `-` and `_`, at most 40, starting with a letter or digit. Optional, since the folder's name is the id without it; with it, an archive installs under that id whatever it's called, and a listing under another id is refused. Never changes once the plugin is listed. |
| `name`, `description`, `author` | As in Rivet Shell: its display name, one line saying what it does, and who made it as people read it. |
| `publisher` | Who publishes it, as an id (`rivetsoft`, `ulinaaron`): the account a marketplace ties its releases to. `author` stays the name people read. |
| `version` | Its own version, as semver: `MAJOR.MINOR.PATCH`, with `-prerelease` and `+build` allowed. One or two numbers, as plugins written before it have (`1.0`), are read with the rest as 0. |
| `license` | An SPDX expression; the list needs one. |
| `homepage`, `repository` | https addresses: where to read about it, and where its source is. |
| `icon` | A square SVG or PNG in its folder. Without one, the app draws its initial. |
| `screenshot.ID` | `FILE\|Caption`: a PNG or JPEG in its folder, for a list's or a marketplace's page. |
| `categories` | One or more of `writing`, `code`, `files`, `appearance`, `productivity`, `integrations`, `utilities`. |
| `tags` | Up to 8 words people might search for it by. |
| `app.ID` | The versions of that app it runs on: `>=0.8.0`, `<2.0.0`, both (`>=0.8.0, <2.0.0`), or `*`. An app it doesn't name: any version. |
| `api` | The plugin API it was written for (its api_version). An app that speaks an older one lists the plugin as needing a newer version of the app, and doesn't run it. |
| `program` | The apps' program. Rivet Shell's is `exec=`, which speaks the shell's JSON lines; the two may name the same script with different arguments. |
| `requires` | `program\|Name`, as in Rivet Shell. |
| `permissions` | `read`, `write`, `network`, comma-separated. |
| `setting.KEY` | `kind\|Label\|Hint`, kind `text`, `folder` or `toggle`, as in Rivet Shell. |
| `KIND.ID` | A contribution (the table above). |

Why `key=value` lines and not TOML or JSON: Rivet Shell's plugins and every Rivet settings file are
already this, the apps already parse it, and keys a reader doesn't know are skipped. A contribution
is one flat line (`panel.ID=…`) rather than a `[section]`, because Rivet Shell 0.7 and earlier read
`plugin.conf` without sections: a `name=` inside a section would rename the plugin there. Flat
lines are skipped by every shell that exists, so one file serves both with no change to the shell.

Every key from `id` to `app.ID` is optional, and an app or a shell that doesn't know one skips it, so a
`plugin.conf` written before them is still a whole manifest and one written after them still loads
on Rivet Shell 0.7. They are what a list or a marketplace shows before anything is installed;
`rivet_ext::manifest` reads them, and a value it can't use (a `repository` that isn't https, an icon
outside the folder, a category not in the list, a range it can't read) is left out and named in
`Manifest::dropped`, like a contribution.

A contribution that can't work as written is left out and the rest of the plugin still loads: one
that names no app, a panel or command with no `program=` to answer it, a template whose file isn't
inside the plugin's folder, a formatter without `permissions=read,write`. `Manifest::dropped` says
why, for the author and for the list's check.

## The runtime

Four ways a plugin could run:

| | WASM components (wasmtime) | A program, JSON-RPC over stdio | A program, Shell's JSON lines | Code in the app (a `.so`, or embedded Lua) |
| --- | --- | --- | --- | --- |
| Languages | Rust, C, Go (TinyGo), JS with a toolchain; no shell scripts or plain Python | any | any | Rust/C ABI, or Lua only |
| Isolation | strong: only what the host gives it | a process: a crash or hang can't touch the app; it can do what the person can | the same | none: a crash is the app's crash |
| Running a formatter, git, a converter | can't start programs without a host call we'd have to design | it just runs them | it just runs them | it just runs them |
| Cost to every app | wasmtime and its compiler: tens of crates, several MB per binary, minutes of build | a few hundred lines of our own and `serde_json` | the same | small, but an ABI to keep stable |
| Cost to authors | a WIT world, bindings, a wasm target | read a line, print a line | read a line, print a line | a Rust crate built against our version |
| Talking back | calls through WIT | requests and answers with ids; many at once | updates and events, no answers to a question | function calls |
| Already in Rivet | no | rivet-tools (MCP), Edit's language servers (LSP) | Rivet Shell's plugins | no |

**The choice: a program speaking JSON-RPC 2.0 over its standard input and output, one message per
line, plus contributions that need no program at all.** It's what MCP and LSP are, so we already
have the code and the habits (`rivet-tools` serves MCP this way, Edit talks LSP this way), and
plugin authors already know it. A request has an id and an answer, which apps need and Shell's
JSON lines don't have: Edit asks "format this text" and must know which answer is which, while
the panel and a command are asked at the same time. It runs any language and any program, which
matters because the most useful plugins wrap programs people already have (rustfmt, Prettier,
ImageMagick, pandoc). And it costs each app a small crate rather than a WebAssembly runtime.

What it gives up is WASM's sandbox: a plugin's program runs as the person. We make up for part of
that with permissions the app holds to, the reviewed list, pinned checksums and revocation (as
Rivet Shell does), and later with an operating system sandbox around the process (below). If we
ever want plugins we can run with no trust at all, `runtime=wasm` can be a second kind of
`program=` speaking the same methods; nothing here rules it out.

**Declarative contributions run nothing.** A template is a Markdown file, a formatter can be a
filter (`rustfmt --emit stdout`: text in, text out, no plugin program), a theme pack will be a
colors file. These need no trust beyond the files themselves, and most plugins will be these.

Rivet Shell's JSON lines stay as they are for the shell: they fit a panel item that streams
updates, and dozens of plugins speak them. A plugin for both has `exec=` for the shell and
`program=` for the apps.

### The conversation

The app starts the program the first time it needs it (a panel shown, a command chosen), in the
plugin's folder, with `RIVET_PLUGIN`, `RIVET_PLUGIN_DIR`, `RIVET_APP` and each setting as
`RIVET_SET_KEY` in its environment. It keeps it running while the app runs, and stops it when the
plugin is turned off, a setting changes (it starts again with the new one) or the app closes. A
program that stops is started again on the next call, at most five times a minute; after that its
calls say it's paused. What it prints on its standard error is passed on to the app's, for its
author, with control characters taken out.

Messages are JSON-RPC 2.0 objects, one per line. The app's requests:

| Method | Params | Answer |
| --- | --- | --- |
| `initialize` | `api`, `app` (`notes`), `version` (the app's), `plugin` (its id), `settings` | anything; sent first, not waited for |
| `panel` | `panel` (its id), `context` | `{"rows": [Row…]}` |
| `click` | `panel`, `row` (the row's `id`), `context` | an Outcome |
| `command` | `command` (its id), `context` | an Outcome |
| `format` | `formatter`, `context`, `tabSize`, `spaces` | `{"text": "…"}` |
| `action` | `action`, `paths` | an Outcome |

and a notification, `exit`, when it's done with the program (it should exit when its input closes
too). The plugin may send the notification `refresh` with `{"panel": ID}`, and the app asks for
that panel's rows again. An error answer's `message` is shown to the person as it is (its first
300 characters), so write it for them.

**context** is where the call comes from: `file` (the open note's or file's path), `folder` (the
vault, or Edit's open folder), `language` (Edit's language id: `rust`, `python`, `shellscript`,
the LSP ids), and, only for a plugin with `permissions=read`, `text` (the whole text) and
`selection` (`[start, end]` in characters).

**A row** is a Rivet Shell menu row: `label`, `sub` (shown on the right), `heading`, `quiet`,
`state` (`normal`, `accent`, `warning`, `danger`: the color of `sub`) and `id` (it can be
clicked). At most 200 rows.

**An Outcome** is what a command, click or action asks the app to do, every key optional:
`message` (shown where the app shows its notes), `copy` (put on the clipboard), `open` (a file to
open, an absolute path), and, only for a plugin with `permissions=write`, `replace` (the open
text's new whole text) and `insert` (put in at the cursor, over the selection). A change from a
plugin without `write` is left out.

`open` is held to what the plugin was given. Notes opens a note in the vault, and Edit a file in
the open folder or beside the open file, wherever `..` or a link in the path really leads. Files
goes to a folder and opens a document in its app; a program, a script or anything else that
would run is shown in its folder instead, for the person to open.

**Limits.** A panel has 5 seconds, a format 10, a command or click 30, a Files action 60; then the
call fails with a message saying it took too long, and the program keeps running for the next.
A line longer than 16 MB is skipped. Of what a program sends on its own, 1,024 messages (32 MB)
wait for the app at once: more are dropped, and a request among them is answered with an error.
A program that stops reading its input is stopped once 64 MB wait for it. A filter may print
64 MB, and one plugin's problems are kept for 64 files at a time.

## Permissions and sandboxing

A plugin's program runs as the person who turned it on. That's the honest starting point, and the
Plugins page says what each plugin can do before it's turned on:

| Permission | What the app does |
| --- | --- |
| (none) | sends paths and the app's own state, never the text |
| `read` | sends the open note's or file's text and the selection. Shown as Reads. |
| `write` | applies `replace` and `insert` from its answers; formatters need it with `read`. Shown as Changes. |
| `network` | shown as Network. Without it, bubblewrap's sandbox has no network, and Landlock's no TCP (Linux 6.7 or later). |

These are held to by the app: a plugin without `read` never receives the text, whatever it asks.
On Linux its program runs in a sandbox too (built, `sandbox`), which holds it to them:

- **bubblewrap** when it's installed and works here (Flatpak's sandbox tool, on nearly every
  desktop that has Flatpak): the system's folders read-only (`/usr`, `/etc`, `/opt` and the
  rest), its own folder read-only, a temporary folder of its own (`$XDG_RUNTIME_DIR/rivet-plugins/ID`,
  as `TMPDIR`), an empty home and `/tmp`, and the files its calls name; no network unless it
  declares `network`.
- **Landlock** (in the kernel since 5.13) otherwise, with no extra program: the same folders
  reachable and nothing else, but the rest is still there to see by name, and the network is held
  only from kernel 6.7, and only for TCP.
- **No sockets out.** Under either, a system call filter keeps the program from making a Unix
  socket, so it can't reach the session bus, Wayland, X11 or the compositor's own socket, and
  without `network` it can make no socket at all (on x86-64 and ARM64). A `socketpair` between
  its own processes works, as pipes do, except a pair of datagram sockets. From Linux 6.12
  Landlock also keeps it from signalling programs outside the sandbox.
- **Nothing of the session.** Under either, the program has a session of its own, with no
  terminal of the app's (its standard error is a pipe the app reads), and the filter keeps it
  from the kernel's keyrings. Under Landlock, `/dev` holds `null`, `zero`, `full`, `random` and
  `urandom` and nothing else, as bubblewrap's does, and the program and what it started end with
  the app.
- **The files its calls name** are a Files action's paths, and the open note or file with its vault
  or folder for a plugin with `read`; read-only, and changeable with `write` too. A call that names
  something the running program can't reach starts it again with that added.
- **Its environment** is `PATH`, `HOME`, the language and its own (`RIVET_*`), never the app's.
- **With neither**, a plugin that runs a program says so on its row ("No sandbox here") and waits;
  Run Without a Sandbox lets it run as the person (`unsandboxed.ID=allowed` in the settings file)
  until it's turned off. `RIVET_PLUGINS_SANDBOX=bubblewrap`, `landlock` or `none` picks one, to
  try a plugin under each.

- **FreeBSD** (where 16 of the apps run): the process boundary and permissions now; Capsicum later.
- **Declarative contributions** run nothing and need no sandbox.
- **Filters** run a program the person installed (rustfmt), but with the plugin's words after it,
  so they run in the same sandbox: the file's folder (or the open folder it's in) and the
  person's own tools (`~/.cargo/bin`, `~/.rustup`, `~/.local/bin` and the like) read-only, no
  network, nothing else of the home. With no sandbox, a plugin with a filter waits for Run Without
  a Sandbox as one with a program does.

What the list adds, as it does for Rivet Shell now: every listing and every update is reviewed by
Rivetsoft before it's merged, each release is pinned by its SHA-256, and a release found harmful is
revoked (`revoked.json`), which turns it off where it's installed and keeps it off.

## Versioning

- **`api=`** is the plugin API's version, one number. Within an API version, changes only add:
  new methods, new optional keys, new contribution kinds. An app skips what it doesn't know, and a
  plugin ignores keys it doesn't know in what it's sent. A change that breaks a plugin is `api=2`,
  and an app keeps speaking 1 for a year after.
- **`version=`** is the plugin's own, as semver (`1.2.0`), and the same text as the release in the
  list. The older one- and two-number versions still read, as `1.0.0` and `1.2.0`, so no listed plugin
  needs a new release for it; the next release of each moves to three numbers.
- **`app.ID=`** in `plugin.conf` is the range of each app's versions it runs on, from the oldest it
  runs on (`>=`) to the first it doesn't (`<`). The list carries the same per release:
  `min_versions: {"notes": "0.8.0"}` (as now, like Rivet Shell's `min_version`) and
  `below_versions: {"notes": "2.0.0"}` (Rivet Shell's list: `below_version`). An app installs the
  newest release whose range takes it.
- **The list's `api`** per release is the plugin API its `plugin.conf` asks for (1 when left out), so
  an app passes over a release for a newer API without downloading it and installs the newest one it
  speaks.
- **`initialize`** tells the plugin the app and its version, for a plugin that does more on newer
  apps.

## Where plugins live, and which are on

Every app looks in the same folders, so a plugin installed once reaches each app it adds to:

| Folder | What |
| --- | --- |
| `$RIVET_PLUGINS/ID/` | While you write one |
| `~/.local/share/rivet-plugins/ID/` | The ones you installed, and your own |
| `~/.local/share/rivet-plugins/included/ID/` | The ones that come with an app, written out by it on start (Readability with Notes, Formatters with Edit, Checksums with Files) |
| `rivet-plugins/ID/` in each of `$XDG_DATA_DIRS` | A system install's |

The first folder with an id wins, so your own copy replaces one that came with an app.

Which are on, and their settings, are in `~/.config/rivet-plugins/settings` (`plugin.ID=on`,
`plugin.ID.KEY=value`), owned by `rivet-ext` and shared: one switch per plugin, turned on from any
app's Preferences, Plugins, for every app it adds to. Each app notices a change within two seconds.
A plugin is off until it's turned on, including the ones that come with an app.

## Installing: the list, Manager and rivet-tui

Built in phase 2, on what Rivet Shell already does:

- **The list (built).** `apps/registry.json` in rivetsoft/plugins, beside `shell/registry.json`, in
  the same shape (id, name, description, author, homepage, license, releases pinned by SHA-256)
  with `apps` (the app ids it adds to) and per-release `min_versions` (`{"notes": "0.8.0"}`), and
  `apps/revoked.json`. Official apps plugins' source is `apps/plugins/ID`, their archives
  `apps/releases/`. Its check (`scripts/check-apps.mjs`) reads each archive's `plugin.conf` with
  the same rules as `rivet-ext` and fails on any line the apps would drop. A plugin that's also a
  Shell plugin is listed in both.
- **`rivet-ext` installs (built).** `rivet_ext::store`: the list and its revocations (kept in
  `~/.local/state/rivet-plugins/revoked.json`, so a revoked plugin stays off offline), choosing
  the newest release that runs on the installed apps, installing from the list (checked against
  its checksum and version), from an archive, a folder or an address, updating and removing, with
  the archive rules (names and links only inside the folder, 32 MB at most). `Store::apps()` is the
  apps' list, installing into `~/.local/share/rivet-plugins`; `RIVET_PLUGINS_REGISTRY` reads
  another. Rivet Shell's `plugin_store.rs` is now its own `Store` (its list, its folder, its check
  that a plugin has `exec=`) over the same code. An app's Host doesn't run a revoked release, and
  its Plugins page says why.
- **Rivet Manager (built)** has a Plugins view: what's installed (with the ones that come with an
  app, and its switch, Update and Remove) and what's in the list (Install), with the apps each adds
  to. It works through `rivet-install`'s `plugins`, which merges the plugins the apps see with the
  list and holds the `plugins` lock, so Manager and rivet-tui never install at once.
- **rivet-tui (built)** has `rivet-tui plugin [list] | available | install ID... | update [ID...|--all] |
  remove ID... | on ID... | off ID...` (an archive, a folder or an address installs that instead of
  an id), with `--json`, and its MCP server `list_plugins`, `install_plugin`, `turn_plugin` and
  `remove_plugin`, each changing nothing without `confirm: true`.
- **The index (built).** `index.json` in rivetsoft/plugins is both lists in one file, made from
  them by its `scripts/build-index.mjs`: each listing with its `list` (`apps` or `shell`), its
  `apps` (`shell` for one from Rivet Shell's list), `official`, and each release's `api` and
  `min_versions` by app, with both lists' revocations. `Store::fetch` reads it first
  (`store::INDEX`, `parse_list`, which keeps the listings of the store's own list) and the list
  itself when the index can't be had, so the apps' store and Rivet Shell's read one file. The two
  lists stay as they are, and `revoked.json` is still read beside each.
- **In an app (built)**, Preferences, Plugins has two tabs, Installed and Get Plugins
  (`rivet_ext::ui::page`, so Notes, Edit and Files draw the same page). Get Plugins lists the
  index's plugins for that app with what each may see and change, and installs or updates one on
  a thread of its own, checked against the list's checksum, into `~/.local/share/rivet-plugins`.
  A revoked release isn't offered, and what's installed stays off until it's turned on under
  Installed. Rivet Shell's Get Plugins window is the shell's own, over the same store.
- **`rivet-build plugin pack`** packs an apps plugin as it packs a Shell one (it checks `program=` or a
  declarative contribution instead of `exec=`), and `rivet-build check` lints a plugin folder.
- **The website** gets a page per plugin, made from the lists as the Plugins page is now: what it
  adds in each app, its permissions, its source and license, and a screenshot from the listing.

## Packages

A plugin travels as one file, the same for Rivet Shell's list, the apps' and a marketplace:

- **`ID-VERSION.tar.gz`**: a gzipped tar holding the folder `ID/` with `plugin.conf` at its top, at
  most 32 MB. Every name stays inside the folder: no absolute paths, no `..`, no links reaching out,
  nothing but files, folders and links. `rivet-build plugin pack` makes it the same way every time (names
  in order, no owners or times), so the same files give the same checksum.
- **`ID-VERSION.tar.gz.sha256`** beside it: the archive's SHA-256, as `sha256sum` prints it, as the
  apps' own releases have. `rivet-build plugin pack` writes it. The list pins the same sum in the release's
  `sha256`, and an app refuses a download that doesn't match; that one sum covers every file inside,
  so the package needs no list of its own.
- **`ID-VERSION.tar.gz.sig`**, later: a detached Ed25519 signature over the archive's bytes. The list's release has
  room for it now, `signature` (its https address), which apps read and keep but don't check yet.
  When releases are signed, the archive and its checksum stay as they are, so every package made
  before then is still a package.

What a list or a marketplace shows is read from the package's `plugin.conf` and copied into the
listing, so nothing has to be downloaded to show it: a listing has `id`, `name`, `description`,
`author`, `homepage`, `license`, `requires` and (the apps') `apps` as now, and `cover`: the
picture Get Plugins shows beside it, the https address of a 1280×720 PNG or WebP of at most 1 MiB.
Unlike the rest, it isn't in `plugin.conf`, and every listing must have one (see Covers in rivetsoft/plugins' README). An app reads it with [`Store::cover`](../crates/rivet-ext/src/store.rs), which
downloads it on a thread, checks its header, and keeps it a week under the cache folder, so it
shows offline; `rivet_ext::ui::cover` draws it. A listing may also have

| Field | What |
| --- | --- |
| `publisher` | `publisher=` |
| `repository` | `repository=` |
| `icon` | its `icon=` at an https address |
| `screenshots` | `[{"url": "https://…", "caption": "…"}]`, its `screenshot.ID=` lines at https addresses |
| `categories`, `tags` | `categories=` and `tags=`, as lists |
| `permissions` | `permissions=`, as a list: what's shown before it's installed |

and each release may have `api`, `below_versions` (`below_version` in Rivet Shell's list) and
`signature`. `rivet_ext::store` reads them all, and an older app or shell skips them. The checks in
rivetsoft/plugins hold each to the archive's `plugin.conf`.

## Rivet Shell: keeping its plugins, and the way in

Nothing changes for Shell plugins in phase 1: the shell reads `plugin.conf` and speaks JSON lines
as before, and the apps' keys are skipped by it. The way they meet:

1. **Now.** A Shell plugin's `plugin.conf` is a manifest already. An app's Shell plugin can add
   to its own app by adding `program=` and contributions to the same file (the Notes plugin could
   add commands to Notes' Quick Actions).
2. **Phase 2.** The shell scans `~/.local/share/rivet-plugins` too, for plugins with `exec=`, and
   reads its folders through `rivet-ext`'s `places`. Its own folder keeps working.
   `rivet-shell plugin` and Get Plugins install through `rivet-ext`. The two lists stay.
3. **Phase 3.** The shell's on and off switches and settings move into the shared settings file,
   copied over once, and `shell/registry.json` and `apps/registry.json` become one list with
   `apps: ["shell"]` for Shell-only plugins. The old list is kept frozen for older shells, as
   `plugins/registry.json` in this repository is for 0.6.

## Marketplace readiness

The pieces a marketplace needs from a plugin are in place: a stable `id` and a `publisher`, semver
versions, the plugin API and each app's range per release, a display name, description, icon,
screenshots, categories, tags, license, homepage and repository, the permissions to show before
installing, and a package with a pinned checksum and a slot for a signature. The marketplace itself
isn't built. What it still needs:

- **One index.** The first step is built: `index.json` holds both lists, with `apps: ["shell"]`
  for Shell-only plugins, made from the lists (Installing, above). What's left: the two lists
  become one (Phase 3, below), made from each release's `plugin.conf` rather than
  written by hand: an author submits a package, and the listing's fields are copied from it. The
  index is served as one signed file with the icons and screenshots beside it, as Rivet Manager's
  app catalog is (docs/catalog.md), so Manager, rivet-tui and the apps fetch one file and check it.
  The two lists stay frozen for older apps and shells, as `shell/v1` is now.
- **Ids that stay put.** One namespace: an id is taken by the first listing that has it and is never
  given to another plugin, even after it's taken out of the list. The index keeps the retired ids.
- **Publishers.** A publisher id tied to the GitHub account (later a Burrow Bubble or website
  account) that submits it, checked on every release, so an update comes only from the account that
  published the plugin. `rivetsoft` is held for Rivetsoft's own plugins, and Official stays what it
  is now: a listing from rivetsoft/plugins' own folders.
- **Signing.** A key per publisher, Ed25519 as the app catalog's signature is (docs/catalog.md), so
  the same code checks both. Its public half goes in the index, and the release's `.sig` is checked
  before installing, on top of the checksum. The index is signed by Rivetsoft's key, which the apps
  carry, as `catalog.json` is.
  Revocation keeps working as now, and a publisher's key can be revoked too.
- **A review flow.** Submissions stay pull requests while there are few, with the check and a
  person's review (CONTRIBUTING.md in rivetsoft/plugins). Later, a submission form that opens the pull
  request, a diff of what changed since the last release for the reviewer, and a closer look for a
  release that asks for a new permission. Every listing and update is still reviewed before it's
  offered.
- **Update checks in Manager and rivet-tui.** Manager and `rivet-tui plugin update` already update from
  the list. They need to check on a schedule (as Rivet Shell checks `revoked.json` every six hours),
  show which plugins have an update with its changes, say when an update asks for a permission the
  installed release didn't have and wait for the person to agree, and pass over a release whose
  `app.ID` range or `api` doesn't fit (`store` already does). The apps' Host should hold an
  installed plugin to its `app.ID` range too, and say why it isn't run.
- **Showing it.** Manager's Plugins view, Get Plugins in the apps and the website's plugin pages show
  the icon, screenshots, categories, tags and the permissions before Install, and let people search
  by tag and browse by category. The website already builds its Plugins page from the list.
- **Packing the rest.** `rivet-build plugin pack` makes apps plugins' packages and their checksums; it
  should also print the whole listing from `plugin.conf` and take `--min-versions` for the apps' list.

## Phases

**Phase 1 (built).** `crates/rivet-ext`: the manifest, the folders, the shared settings, the
JSON-RPC process and filters, and with its `ui` feature the Plugins page and a panel's rows.
Rivet Notes: Preferences, Plugins; plugin panels as cards in Peek; plugin commands in Quick
Actions; plugin templates in New from Template and Insert Template; Readability, which comes with
it. Rivet Edit: Preferences, Plugins; plugin commands in Quick Actions; plugin formatters for
Format Document (before the language server's) and Format on Save; Formatters, which comes with it.
Rivet Files: Preferences, Plugins; plugin actions in the right-click menu; Checksums, which comes
with it.

**Phase 2.** Built: the apps' list, installing from it (`store`, Rivet Shell's installer moved in),
Manager's Plugins view, `rivet-tui plugin`, and the sandbox on Linux. To come: commands in Files'
Quick Actions; Edit's language servers and side panel; menu items; theme packs; Get Plugins in the
apps; the site's pages; the shell reading the shared folders.

**Phase 3.** File-type handlers; one list; the shell's switches in the shared file.

**Marketplace groundwork (built).** The manifest's listing keys (`id`, `publisher`, semver `version`,
`homepage`, `repository`, `icon`, `screenshot.ID`, `categories`, `tags`, `app.ID`), the listing's
fields for them and each release's `api`, `below_versions` and `signature`, read by
`rivet_ext::manifest` and `rivet_ext::store`; packages with their `.sha256`; and the checks in
rivetsoft/plugins taking them. What's left is in Marketplace readiness, above.

## Writing one

Copy `apps/rivet-notes/data/plugins/readability` (Python, about 200 lines) or
`apps/rivet-edit/data/plugins/formatters` (no program) to `~/.local/share/rivet-plugins/` under
another name, or point `RIVET_PLUGINS` at a folder of your own while you write it. Turn it on in
the app's Preferences, Plugins. Your program's standard error shows in the terminal you started the
app from.
