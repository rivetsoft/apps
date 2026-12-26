# The extensions API for Rivet Notes and Rivet Edit

**Status: API 3 built.** This is API 2 and 3 of the apps' plugins (docs/extensions.md is API 1,
the manifest, the runtime, the sandbox and installing). It's what an editor's extensions grow
from: plugins that follow what the person is doing, read and change the open document, put
words in the status bar and marks under the text, and answer their own keys. Built so far, in
`crates/rivet-ext-protocol` (the messages), `crates/rivet-ext` (the app's side),
`crates/rivet-plugin` (a small Rust SDK with five examples) and both apps:

- versions and capabilities, negotiated in `initialize`
- events: open, change (after a pause in typing), save, close, focus, folder
- reading the open document, and changing it as one undo step
- commands with keys of their own
- status bar items
- diagnostics (Edit)
- API 3: completions and hovers (Edit, beside its language server's, and Notes), `choice` and
  `number` settings with `settings/changed`, a data folder and small stored values per plugin,
  Notes code-block renderers drawn from a declarative view, and link and tag providers, all
  within time budgets and cancelled with `$/cancel`

The rest of this page is the design for the parts still to build, marked **(to build)**. Every
API 1 and API 2 plugin keeps working unchanged.

Rivet's design is its own. Other editors' extension systems were looked at for what people
expect an extension to be able to do, never for their code, schemas or words.

## What we hold to

- **The app draws everything.** A plugin says what to show as data: words, rows, ranges,
  severities, a tree of controls from a fixed list. The app draws it with `rivet-look`, so it looks
  right in Retro, Modern and Glass, and no plugin ever draws pixels.
- **A plugin can never freeze the window.** Its program runs in its own process. Nothing on the
  window's thread waits for it: answers arrive on a reading thread and wake the window
  (`Host::set_waker`), and the app takes them at its next frame.
- **Asked for, declared, held to.** What a plugin may see and change is in its manifest, shown
  before it's turned on, enforced by the host (a request it may not make is refused before the app
  sees it) and by the sandbox around its process.
- **Additive versions.** Within an API version things only get added, and every side skips what it
  doesn't know.

## Versions and capabilities

`api=` in `plugin.conf` is the API version a plugin is written for (the manifest's api_version;
`api=` because Rivet Shell's plugins and API 1 already use that key). The app speaks every version
from `API_MIN` to `API` (`rivet_ext_protocol::API` is 3, `API_MIN` is 1). A plugin is offered
the lower of its own `api=` and the app's `API`, so an API 2 plugin under an API 3 app is spoken
to in API 2 and never sees an API 3 message.

`initialize` is the handshake:

```json
{"jsonrpc":"2.0","id":0,"method":"initialize","params":{
  "api":2,"apiMin":1,"app":"notes","version":"0.9.0","plugin":"word-goal",
  "capabilities":["panels","events","document.read","document.edit","commands.keys","statusBar"],
  "settings":{"goal":"750"}}}
```

and an API 2 plugin answers with the version it will speak, which must be one the app named,
and the capabilities it means to use:

```json
{"jsonrpc":"2.0","id":0,"result":{"api":2,"uses":["events","statusBar"]}}
```

- A plugin uses only the capabilities the app names. Rivet Notes names everything but
  `diagnostics` for now; Rivet Edit names everything but `codeblocks`, `links` and `tags`, which
  are Notes' own. An app that doesn't name one simply
  never sends or reads that part, so a plugin checks (`Cx::can` in the SDK) and does without.
- A plugin whose answer names a version the app doesn't speak is stopped, and the person reads
  "Word Goal doesn't work with this version of the app".
- An API 1 plugin's answer isn't read, as before.

| Capability | What it gives |
| --- | --- |
| `panels` | API 1: panels, commands, outcomes |
| `events` | `event` notifications for what the plugin listens for |
| `document.read` | `document/read` |
| `document.edit` | `document/edit` |
| `commands.keys` | keys for commands |
| `statusBar` | status bar items |
| `diagnostics` | `diagnostics/set` |
| `complete` | API 3: `complete` |
| `hover` | API 3: `hover` |
| `codeblocks` | API 3: `codeblock/render` (Notes) |
| `links` | API 3: `links` (Notes) |
| `tags` | API 3: `tags` (Notes) |
| `storage` | API 3: `storage/get`, `storage/set` and the data folder |
| `settings.changed` | API 3: `settings/changed` instead of a restart |

### Deprecation

- A change that breaks a plugin is a new API version, never a change inside one.
- When `API` goes up, `API_MIN` stays where it was for at least a year, and for at least two
  releases of each app. The release that raises `API_MIN` says so in its changelog. The Plugins page
  shows a plugin written for a version the app no longer speaks as needing an update, and doesn't
  run it.
- A capability is never taken back within a version. An app can stop naming one when it's
  replaced, and only in a new API version.
- The manifest follows the same rule: new keys only, and a key a reader doesn't know is skipped.

## The manifest, for API 2

Everything in docs/extensions.md still holds. API 2 adds:

```ini
api=2
program=./word-goal
permissions=read,write
# what the program is started for, and sent
listen=open,change,close
# a status bar item: its id and its name where the app lists them
status.goal=notes|Word goal
# a command with its keys
command.date=notes|Insert Today's Date|Ctrl+Alt+D
setting.goal=text|Goal|Words to aim for in each note (500 when empty)
```

- **`listen=`**: `open`, `change`, `save`, `close`, `focus`, `folder`. A plugin that listens is
  started as soon as the app has something to send it. A plugin that doesn't listen is started on
  its first call, as in API 1.
- **`status.ID=APPS|Name`**: a status bar item. It shows nothing until the program sets its words.
- **`command.ID=APPS|Title|Keys`**: keys as the menus write them (`Ctrl+Alt+D`). The app's own
  keys always win: a plugin's key that the app already uses, in any scope, does nothing.
  Super belongs to the desktop. **(to build)** The Keyboard page lists plugin commands so the
  person can change their keys, and shows a clash between two plugins.

All three need `api=2`. In an API 1 plugin they're left out, and `Manifest::dropped` says why.

API 3 adds, each needing `api=3`:

```ini
api=3
permissions=read
# completions in these apps, asked for after these characters (and while a word is typed)
complete.emoji=edit,notes|:
# hovers in these apps
hover.emoji=edit,notes
# fenced blocks of these languages, drawn by the plugin (Notes only)
codeblock.chart=notes|chart
# links and tags a note has beyond its own (Notes only)
links.mentions=notes|Mentions
tags.people=notes|People
setting.insert=choice:emoji,shortcode|Insert|What a suggestion puts in the text
setting.most=number:1..50|Most|The most bars a chart shows
```

`complete`, `hover`, `links` and `tags` read the document, so they need the `read` permission;
`codeblock` gets only the block and the note's path, and doesn't.

## Document access

Positions are characters (Unicode scalar values) from the start of the text, the way the apps'
editors count them. Never bytes, never UTF-16 units. A document has a **version** that goes up
with every change.

- **`document/read`** (plugin to app, needs `read`): answers
  `{"file", "version", "language", "text", "selections": [[anchor, cursor], …]}`. The main
  selection comes first; an empty one is a cursor.
- **`document/edit`** (needs `read` and `write`):
  `{"version": 7, "edits": [{"start", "end", "text"}…], "label": "Insert Today's Date"}`.
  - Every edit's range refers to the text at `version`, and no two may overlap.
  - The app makes all of them as **one step**, which one Undo takes back.
  - It answers `{"applied": true, "version": 8}`, or `applied: false` with a reason when the
    document has moved past `version` or a range doesn't fit. Nothing is half-applied.
  - The cursor moves with the text, or goes where `selections` says.
  - This is optimistic concurrency, so a plugin that loses the race reads again and retries.
- **Events** carry the document too (`text` and `selections` only with `read`), so most plugins
  never need to call `document/read`.
- **(to build)** `document/open {file}`: open a file in the app, within the vault or folder, for
  plugins with `files` (below). Other files: `document/read` with a `file` for those.
- **(to build)** Multiple cursors in Edit: `selections` already carries them; Edit sends only the
  main one today.

API 1's `replace` and `insert` outcomes still work, and are each one step too.

## Events

The `event` notification: `{"event": "change", "document": {…}, "folder": "/home/…/Notes"}`.

| Event | When | Notes | Edit |
| --- | --- | --- | --- |
| `open` | a document is shown (opened, or its tab chosen) | built | built |
| `change` | the shown document changed, once it's been still for 300 ms; only the last of a burst is sent | built | built |
| `save` | it was written to disk | built | built |
| `close` | it's no longer the one shown | built | built |
| `focus` | the window gained or lost the keyboard (`focused`) | built | built |
| `folder` | a vault or folder was opened | built | built |

Sending the whole text with every change is simple and, after the debounce, cheap for notes and
most source files. **(to build)** A plugin that asks for it gets `change` as edits since the last
version instead (`changes: [{start, end, text}]`), for files of megabytes.

## Commands, keys and the palette

API 1's commands are Quick Actions entries already (the palette). API 2 adds keys
(`commands.keys`), taken after the app's own keys each frame (`rivet_ext::ui::take_keys`), and lets
a status item run one of the plugin's commands. **(to build)** Menu items (`menu.ID=`, API 1's
phase 2) and commands with arguments (`{"command": "date", "args": {…}}`, passed through from a
status item or another command).

## The status bar and panels

- **Status items (built).** The plugin sends `status/set {"id", "text", "tooltip", "command"}`
  and `status/clear {"id"}`.
  - Text is cut at 40 characters, the tooltip at 200.
  - The app draws the items after its own, in its quiet status color.
  - A click runs `command`.
  - An item a plugin didn't declare for this app is ignored.
  - Items go away when their plugin stops.
- **Sidebar panels (to build).** API 1's panels are rows (Peek cards in Notes). API 2's panels
  are a declarative view tree. The plugin sends it, and the app draws it with `rivet-look`:

  ```json
  {"view": {"kind": "list", "items": [
    {"kind": "section", "title": "Overdue"},
    {"kind": "row", "id": "t1", "label": "Send the invoice", "sub": "2 days late", "state": "danger"},
    {"kind": "toggle", "id": "done", "label": "Show finished", "on": false},
    {"kind": "button", "id": "refresh", "label": "Check Again"}]}}
  ```

  - The kinds are a closed list: `section`, `row`, `text` (plain or Markdown through `rivet-md`),
    `toggle`, `choice`, `field`, `button`, `progress`, `tree`. Nothing else.
  - The app sends `view/act {"id", "value"}` for each interaction, and the plugin answers with a
    new tree or a patch (`{"replace": id, "with": node}`).
  - Panels live in Peek (Notes) and the side panel (Edit), each with the plugin's name and icon
    on its tab.
  - Limits: 2000 nodes, and 20 updates a second, past which updates are merged.

## Decorations and diagnostics

- **Diagnostics (built in Edit).** The plugin sends
  `diagnostics/set {"file", "version", "items": [{"start", "end", "severity", "message"}]}`.
  - Severity is `error`, `warning`, `info` or `hint`.
  - The list replaces that plugin's last one for that file, and an empty list clears it.
  - Edit draws them as it draws the language server's: underlines, the gutter, the status bar's
    count, and the problem list. Each message names the plugin that found it.
  - Kept: at most 1000 per file per plugin.
  - They go when the plugin stops or clears them.
  - **(to build)** Notes underlines them in the editor, where its spelling marks go.
- **Decorations (to build).** `decorations/set {"file", "version", "items": [{"start", "end",
  "style"}]}`:
  - `style` is one of a fixed set the app draws: `highlight`, `underline`, `strike`, `dim`,
    `badge` (a short label after the line), and `gutter` (one of `rivet-look`'s symbolic icons).
  - `color` is one of the theme's: `accent`, `warning`, `danger`, `success`, `quiet`.
  - Plugins never name RGB, so a decoration looks right in every style and theme.
  - Ranges move with edits until the plugin sends new ones (`protocol::shift`).

## Completions and hovers (built, API 3)

Requests from the app, with the document and the position:

- `complete {"document", "at", "trigger"}` → `{"items": [{"label", "detail", "kind", "filter",
  "insert" | "edit": {"start", "end", "text"}}]}`
  - `trigger` is the character that asked, when one did (`:`). `Complete::typed` in the protocol
    crate gives the word being typed before `at`.
  - `kind` is one of `text`, `emoji`, `link`, `tag`, `keyword`, `function`, `variable`, `value`,
    `file`; another is read as `text`. `filter` is what typing is matched against (the label when
    left out). At most 100 items are kept.
  - Edit puts them after its language server's suggestions, before its own words.
  - Notes shows them where its `[[` and `#` suggestions show.
  - 300 ms each. A late answer is dropped, and the app sends `$/cancel` (below) when typing goes
    on before it arrives.
- `hover {"document", "at"}` → `{"text": Markdown, "range": [start, end]}`, or null for nothing.
  - Edit adds it to its hover card under the language server's. Notes asks when the pointer
    rests on a link or a tag, and shows the answers in a card of its own.
  - 500 ms, and at most 4000 characters.

## Notes: Markdown, links, tags and the vault

- **Post-processors (to build).** `markdown.transform {"document", "blocks"}` → spans to restyle or replace
  in reading view and live preview. Spans are given as ranges with a decoration style, or with a
  view tree for a block. They never touch the note's text, which stays the person's plain
  Markdown.
- **Code-block renderers (built, API 3).** `codeblock.ID=notes|LANGUAGES` in the manifest. Notes
  sends `codeblock/render {"language", "text", "file"}`, and the plugin answers `{"view": node}`,
  or null to leave the block as code. Notes draws the view in place of the fenced block in live
  preview (when the cursor isn't in it) and in reading view, and keeps it until the block changes.
  - The view is the closed list in `rivet_ext_protocol::view`: `list`, `section`, `row`, `text`
    (`quiet`, `mono`), `progress` (`value` from 0 to 1) and `tree`. A `state` is one of the theme's
    tones: `normal`, `accent`, `success`, `warning`, `danger`, `quiet`. A kind it doesn't know is
    left out.
  - At most 2000 nodes, 8 deep. 2 s to answer; until then, and after a failure, the block shows as
    code.
  - No HTML and no pictures from the plugin's program. **(to build)** A picture inside the vault,
    for a plugin with `files`.
- **Link and tag providers (built, API 3).** `links {"document"}` → `{"links": [{"target",
  "start", "end", "kind"}]}`, and `tags {"document"}` → `{"tags": [...]}`, asked for each note in
  the background (2 s each) and again when the note changes. Notes adds them to the note's own:
  Peek's backlinks, the graph and the tags list. A provider adds links and tags; it never
  removes the ones the note has. At most 500 from one plugin per note.
- **Vault queries (to build).** `vault/query {"tags", "text", "where": {property: value}, "limit"}`, from
  plugin to app, needs `files`. It answers notes' paths, titles, tags and properties from Notes'
  own index, so a plugin doesn't read every file itself.

## Edit: language features and an LSP bridge (to build)

Edit already runs language servers (`src/lsp.rs`). A plugin can add to that in two ways:

1. **A language server it names.** `language.ID=edit|Name|EXTENSIONS|SERVER` (API 1's phase 2).
   Edit runs the server with its own LSP client, as it runs rust-analyzer. The plugin's program
   isn't involved, so it gets every LSP feature Edit has. This is the bridge: an existing language
   server needs no Rivet code at all.
2. **Features from its program.** `complete`, `hover`, `diagnostics/set`, decorations, formatting
   (API 1) and **(to build)** `definition` and `symbols`, in the same shapes as above. For a
   language without a server, or a feature that isn't per-language (TODOs, spell checking,
   licence headers).

Positions are characters here. An LSP bridge converts at the edge, as Edit does for its servers
now.

## Settings and storage

- **Settings (built).** `setting.KEY=text|folder|toggle`. The app draws them on
  Preferences, Plugins, and sends them in `initialize` and as `RIVET_SET_KEY`. A change restarts
  the program.
  - API 3 adds `choice:A,B,…` (a drop-down of those values) and `number:MIN..MAX` (a box that
    takes only a number, kept within that range). In an older plugin they're shown as text.
  - An API 3 plugin running when a setting changes gets `settings/changed {"settings"}` instead
    of being restarted.
- **Storage (built, API 3).**
  - A folder of its own, `~/.local/share/rivet-plugins-data/ID/`, given to the program as
    `RIVET_PLUGIN_DATA` and writable in its sandbox while it holds less than 64 MB and 10,000
    files (read-only past either). It's kept when the plugin is updated or removed, as its
    settings are. **(to build)** Remove offering to delete it.
  - `storage/get {"key"}` → `{"value"}` (null when unset) and `storage/set {"key", "value"}`
    (no `value` removes it) → `{"ok": true}`, for a few small
    values, kept in the shared settings file beside its switch.
    A key is up to 64 letters, digits, `-`, `_` and `.`; a value is up to 4096 characters; a plugin
    keeps at most 64 values.

## Permissions

| Permission | What it lets a plugin do | Enforced by |
| --- | --- | --- |
| (none) | paths and the app's state; status items, diagnostics, commands | the host |
| `read` | the open document's text and selections, in events and `document/read` | the host, and the sandbox (only that file and its folder are reachable) |
| `write` | `document/edit`, API 1's `replace` and `insert` | the host, and the sandbox (those files writable) |
| `network` | the network | the sandbox: none without it (bubblewrap; TCP under Landlock) |
| **`files`** (to build) | the whole vault or folder, read-only (`write` too to change files there), `vault/query` and `document/open` | the host, and the sandbox (the folder reachable) |
| **`run`** (to build) | starting other programs the person has (a formatter, `git`) | the sandbox: without it, only the plugin's own folder and its interpreter can be run |

- The Plugins page shows each permission before the plugin is turned on: Reads, Changes,
  Network, and (to build) Reads your notes, Runs programs.
- **(to build)** A plugin update that asks for a permission it didn't have stays off until the
  person agrees, in one sentence with Allow and Not Now. Those words go through the copywriter
  (APPS-260) before they ship.

## Budgets: time, cancellation, crashes

| | Limit |
| --- | --- |
| `initialize` | 10 s; until then calls wait in the pipe, not in the window |
| panel | 5 s |
| format | 10 s |
| command, click | 30 s |
| Files action | 60 s |
| completion | 300 ms |
| hover | 500 ms |
| code block, links, tags | 2 s |
| `change` | debounced 300 ms; only the latest is sent |
| requests a plugin has waiting for the app | 16; more are refused |
| a line | 16 MB, longer ones skipped |
| messages a plugin sent that wait for the app | 1,024 (32 MB); more are dropped, a request among them answered with an error |
| input a program hasn't read | 64 MB; past it the program is stopped |
| an error's message | 300 characters |
| a filter's output | 64 MB |
| status text | 40 characters |
| diagnostics | 1000 per file, for 64 files a plugin |

- A call past its limit fails with a message, and the program keeps running.
- A program that stops fails its calls. It's started again on the next one, at most five times a
  minute; after that it's paused, and the person reads why.
- `$/cancel {"id"}` from the app when an answer is no longer wanted (typing moved on, or it's
  late), so a plugin can stop working. The SDK answers a request cancelled before its turn with
  error -32800. A plugin ignoring it costs only its own CPU, and its late answer is dropped.
- **(to build)** A plugin whose program uses more than 1 GB, or a whole core for 30 seconds while
  nothing is waiting on it, is stopped and paused, by cgroup where the sandbox has one.

The window never waits. `Host::poll` only takes what has arrived, and the reading thread wakes
the window when something does, so a plugin that sends nothing costs no frames.

## How it relates to API 1

Everything in docs/extensions.md keeps working, unchanged:

- An API 1 plugin gets `initialize` with more fields, which it ignores. It never receives events,
  and its outcomes are applied as before.
- A plugin moves to API 2 by setting `api=2` and answering `initialize` with `{"api": 2}`. Its
  panels, commands, templates, formatters, actions and settings stay the same.
- A plugin moves to API 3 by setting `api=3` and answering `{"api": 3}`; an API 2 plugin keeps
  getting API 2.
- Rivet Shell's plugins (`exec=`, JSON lines) are untouched.
- The sandbox, the shared settings, installing and the list are the same. API 2 adds no new
  process.

## Writing one in Rust

`crates/rivet-plugin` is the SDK: implement `Plugin` (every method optional) and call
`rivet_plugin::run`. `Cx` sends status items, diagnostics and messages, and reads and edits the
document, gets and sets stored values (`get`, `set`) and finds its data folder (`data_dir`). It
waits for the app's answer and holds whatever else arrives meanwhile. API 3's requests are the
`complete`, `hover`, `codeblock`, `links` and `tags` methods, and `settings_changed`. The examples,
each a folder with its `plugin.conf`:

- **`examples/word-goal`** (Notes, API 3): how far the open note is toward a word goal (its Goal
  number setting), in the status bar, and Insert Today's Date (Ctrl+Alt+D) as one undo step. It
  stores its best count and writes `met.txt` in its data folder.
- **`examples/todo-highlighter`** (Edit): TODO, FIXME, XXX and HACK notes as diagnostics, a count
  in the status bar, and List TODOs (Ctrl+Alt+T).
- **`examples/emoji`** (Notes and Edit, API 3): completes `:shortcodes:` and names the emoji under
  the pointer in a hover; its Insert choice puts in the emoji or the shortcode.
- **`examples/chart`** (Notes, API 3): draws ```` ```chart ```` blocks (`Mon: 3` lines) as bars, in
  the order and number its settings say.
- **`examples/mentions`** (Notes, API 3): `@Name` as a link to that person's note and a
  `#people/name` tag.

```sh
cargo build --release -p rivet-plugin --example word-goal
mkdir -p ~/.local/share/rivet-plugins/word-goal
cp crates/rivet-plugin/examples/word-goal/plugin.conf target/release/examples/word-goal ~/.local/share/rivet-plugins/word-goal/
```

Then turn it on in Notes' Preferences, Plugins. `crates/rivet-plugin/tests/e2e.rs` runs the
examples under the apps' host end to end. A plugin in any other language speaks the same JSON
lines; the protocol crate's types are the reference.
