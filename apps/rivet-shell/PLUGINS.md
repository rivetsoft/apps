# Rivet Shell plugins and hooks

A plugin is a folder with a `plugin.conf` and a program. The shell runs the program, shows what
it says as an item on a panel (with a menu when it gives one), lists its entries in the launcher,
shows its settings in Settings, and tells it what happens.
Plugins are separate programs in any language: one that crashes or hangs can't take the shell
with it.

**Hooks** are the same events without a plugin: a command of your own, run when something
happens (Settings, Plugins, Hooks).

## Where plugins live

| Folder | What |
| --- | --- |
| `PREFIX/share/rivet-shell/plugins/NAME/` (beside the program, when that isn't your own plugins folder, and each of `$XDG_DATA_DIRS`) | The ones that come with the shell: Disk Space and the Start Menu |
| `~/.local/share/rivet-shell/included/NAME/` | The same, for an install into `~/.local/bin`: the install puts it here, and the shell writes it on startup if it isn't there yet |
| `~/.local/share/rivet-shell/plugins/NAME/` | The ones you installed (official or third-party, see Installing one), and your own |
| `$RIVET_SHELL_PLUGINS/NAME/` | While you write one |

The folder's name is the plugin's id. A plugin does nothing until it's turned on in Settings,
Plugins; then its item (`plugin:NAME`) can go on any panel (Settings, Panels, Add Item), in a
group with its own colors like any other item. A plugin is a program that runs as you: turn on
only ones you trust.

## plugin.conf

```ini
name=Disk Space
description=Free space on your disk
author=You
version=1
# from the plugin's folder, with its arguments; or a command on PATH
exec=./disk.sh /
# poll (the default) or stream
mode=stream
# poll: seconds between runs
interval=30
# the shell's events it's told of, besides its own clicks
events=unlock,wallpaper
# @disk in the launcher shows only its entries
keyword=disk
# an app's plugin: the program it needs and the app's name; without that program
# the plugin doesn't run, and Settings says what it needs
# requires=rivet-notes|Rivet Notes
```

A line is a comment only when it starts with `#`: a `#` after a value is part of the value.

## What a plugin says

A JSON object; every key is optional.

| Key | What |
| --- | --- |
| `text` | The item's text |
| `icon` | An icon's name in the icon theme (`drive-harddisk`), or a picture's path |
| `tooltip` | Shown on hover |
| `state` | `normal`, `accent`, `warning` or `danger`: the text's color |
| `hidden` | `true` takes the item off the panel for now |
| `badge` | `true` puts a dot on the item: something wants attention |
| `menu` | Rows shown when the item is clicked: `[{"id":"…","label":"…","sub":"…"}]` (more below) |
| `launcher` | Entries in the launcher: `[{"id":"…","label":"…","icon":"…","query":true}]` (more below) |
| `notify` | A notification: `{"summary":"…","body":"…"}` |
| `run` | A `rivet-shell msg` command for the shell: `"launcher"`, `"volume up"`, `"lock"`… |
| `events` | Events for the panel's calendar (more below) |

### Menu rows

A row with an `id` can be clicked (the plugin is told: `menu`, with the `id`); one without is
only shown. Besides `id`, `label` and `sub`:

| Key | What |
| --- | --- |
| `heading` | `true`: a small title over the rows after it, or a line when it has no `label` |
| `icon` | An icon before the label |
| `mark` | A task's box before the label: `" "` to do, `"/"` started, `"x"` done |
| `state` | The color of `sub`: `normal`, `accent`, `warning`, `danger` |
| `quiet` | `true`: in weaker text |
| `menu` | Rows of its own, in the same form: clicking the row shows them in the menu's place, under a row that goes back (one level down; a row inside has no `menu` of its own) |

### Launcher entries

An entry shows in the launcher once something is typed that matches its `label`. With
`"query": true` it also shows, last, for anything typed, as `label “the words”`. Choosing one
tells the plugin: `launch`, with the entry's `id` and, for the second kind, the words as `query`.
An entry has a `sub` (shown after its name in a list) and an `icon` too.

**Commands.** With `keyword=ftp` in its `plugin.conf`, a plugin has a word in the launcher:
`@ftp` shows only its entries, all of them, and words after it search them by `label` and `sub`
(`@ftp work`). Once the whole word is typed it shows as a badge, and Backspace in the empty field
takes it off. `@` alone lists the words there are; choosing one puts in its badge. An entry with
`"scoped": true` shows only under the plugin's word, never in an ordinary search: for long
lists (every note, every bookmark) that shouldn't crowd the apps.

### Calendar events

A plugin that lists `month` in `events=` is told which days the panel's calendar shows each time
it opens or moves to another month: `{"event":"month","from":"2026-10-26","to":"2026-12-07"}`
(`to` is the day after the last). It answers with `events`, its events on those days:

```json
{"hidden":true,"events":[{"id":"…","day":"2026-11-24","title":"Lunch","time":"12:00","color":"#e0573f"}]}
```

An event with an online meeting may add `join`, the meeting's `https://` link, and `service`, its
name (`"Google Meet"`): the row then has a Join button that opens the link.
An event over several days comes once for each day. `time` is empty for a whole day (and for the
days after the first of one that runs over midnight). The calendar puts a dot under each day
with events, one for each color, and lists the chosen day's under the month; clicking one tells
the plugin `open` with its `id`. Each list replaces the one before. `hidden` keeps a plugin that
only gives events off the panel. Rivet Calendar's plugin is one (`rivet-calendar shell-plugin`).

## On the overview

The overview (the clock opens it when Settings, Desktop says so) has a dashboard of cards, and
any plugin that's on can be one of them: Customize, then add it. There's nothing extra to say in
`plugin.conf` or in the plugin's answers. The card is made from what the item already says:

| Card | From |
| --- | --- |
| Title | `icon`, the plugin's `name` and `text` |
| Rows | The first 4 rows of `menu` that have a `label` |

Clicking the title tells the plugin `click` with `button` `left`. Clicking a row tells it `menu`
with the row's `id`; a row with a `menu` of its own opens the item's menu instead. A plugin that
is `hidden` has no card. The plugin doesn't need to be on a panel.

## Settings of its own

A plugin asks for settings in its `plugin.conf`; they show under it in Settings, Plugins, while
it's on:

```ini
setting.vault=folder|Vault|The folder of notes to show
setting.label=text|Label|What to call it
setting.all_tasks=toggle|Show every task
```

The kind (`folder`, `text` or `toggle`), then the label, then a hint. The program finds each in
its environment as `RIVET_SET_` and the key in capitals (`RIVET_SET_VAULT=/home/me/Notes`; a
toggle that's on is `true`; one never set is missing), and is started again when one changes.
They're kept in the shell's settings file as `plugin.ID.KEY=value`.

## The two modes

**poll**: the program is run every `interval` seconds, and again for each event. Its whole
output is its answer (keys left out are empty). Plain text works too: the first line is the
text, the second the tooltip, the third the state. What happened is in its environment:
`RIVET_EVENT=click`, `RIVET_BUTTON=left`. A whole plugin:

```sh
#!/bin/sh
# plugin.conf: name=Load / exec=./load.sh / interval=10
cut -d' ' -f1 /proc/loadavg
echo "Load average"
```

**stream**: the program is started once and kept running (started again if it stops, up to five
times a minute). Each line it prints is an update (keys left out keep what they were), and what
happens is written to its input, a JSON object per line: `{"event":"click","button":"left"}`.
When its input closes, it should exit.

## What a plugin is told

Its own item's events, always:

| Event | With |
| --- | --- |
| `start` | (the first run) |
| `poll` | (poll mode: a run because `interval` passed) |
| `click` | `button`: `left`, `middle`, `right` |
| `scroll` | `direction`: `up`, `down` |
| `menu` | `id`: the row clicked |
| `launch` | `id`: its launcher entry chosen; `query`: the words typed, or empty |
| `open` | `id`: one of its `events` clicked in the calendar |

The shell's events, when listed in `events=` (and for hooks):

| Event | When | With |
| --- | --- | --- |
| `start` | The shell started | |
| `lock`, `unlock` | The screen was locked, unlocked | |
| `idle` | A step of idle was reached | `stage`: `dim`, `lock`, `screen-off`, `suspend` |
| `active` | Someone is back | `stage` |
| `wallpaper` | The wallpaper changed | `path` |
| `colors` | The desktop's colors were made again (matugen) | |
| `style` | Dark or light was chosen | `mode`: `dark`, `light` |
| `notification` | A notification arrived | `app`, `summary`, `body`, `urgency` |
| `dnd` | Do Not Disturb turned on or off | `on` |
| `workspace` | Another workspace is in front | `key`, `name` |
| `media` | What's playing changed | `title`, `artist`, `player`, `playing` |
| `month` | The calendar shows a month (not for hooks) | `from`, `to` |

In the environment (poll plugins, hooks) each comes as `RIVET_` and its name in capitals:
`RIVET_EVENT=idle RIVET_STAGE=screen-off`. Every plugin also gets `RIVET_PLUGIN` (its id) and
`RIVET_PLUGIN_DIR` (its folder).

## API 2: popups, menu slots and calls

A plugin written for this shell says so in its `plugin.conf`:

```ini
shell_api=2
mode=stream
# what it may ask the shell for (see Calls)
permissions=apps,launch,recent
# where turning it on puts its item: the start or the end of the first panel
place=start
```

`shell_api=` is the shell's own plugin API, apart from `api=`, which is the apps' (a plugin for
both says each). A plugin without `shell_api=` is API 1 and is spoken to exactly as above. One
that asks for a newer API than the shell's isn't run, and Settings, Plugins says it needs a
newer Rivet Shell; so is one whose `shell_api=` or `api=` isn't a number. An API 2 plugin's
`start` event carries `"api":2`, the shell's own. Everything below is for stream plugins; a poll
plugin's answers to calls are dropped.

`permissions=` is shared with the apps too: each reads its own names in it and passes over the
other's. The shell's are `apps`, `launch`, `pins`, `recent`, `user`, `power` and `keys`, and
Settings, Plugins shows them under the plugin before it's turned on.

What a plugin prints is read a line at a time, and a line may be at most 1 MB (a poll plugin's
whole answer too): a longer one is skipped. In a popup or a menu entry, a text is cut at 500
characters.

### Its own popup

With `popup` in what it says, clicking the plugin's item opens a popup at the panel's edge
instead of its `menu`. The plugin says what's in it; the shell draws it in every style, fills
in what only it knows (the apps and their icons, your name and picture, the power actions this
computer allows), and does the searching, the keyboard and the screen reader's names itself.
`"popup":null` takes it away again.

```json
{"popup":{"title":"Start","width":560,"height":620,"back":"","banner":"Rivet","body":[
  {"kind":"search","hint":"Search apps and files"},
  {"kind":"section","title":"Pinned","button":{"id":"all","label":"All Apps"}},
  {"kind":"apps","id":"pinned","apps":["firefox","rivet-files"],"columns":6,"reorder":true,
   "marked":["firefox","rivet-files"],
   "menu":[{"id":"unpin","label":"Unpin from Start","when":"marked"}]},
  {"kind":"strip","items":[{"kind":"user"},{"kind":"power","actions":["lock","suspend","logout","restart","shutdown"]}]}
]}}
```

| Key | What |
| --- | --- |
| `title` | Its name for the screen reader |
| `width`, `height` | In points: 280 to 900 wide (560 when left out), 200 to 1000 high (620) |
| `back` | A node's `id`: Esc with nothing typed tells the plugin `back` for it instead of closing |
| `banner` | Words down the left side, drawn in Aged Beige only |
| `body` | The nodes, top to bottom: at most 400, nested two deep |

| Node `kind` | Keys | What |
| --- | --- | --- |
| `search` | `hint` | A search field the keyboard types into as soon as the popup opens. While something is typed, the shell shows what matches in place of the body: apps by name or category, then the popup's own `rows` |
| `section` | `title`, `button` (`id`, `label`, `back`) | A heading, with a button at its end; `back` puts an arrow before the button's label |
| `apps` | `id`, `apps`, `layout`, `group`, `columns`, `reorder`, `marked`, `menu`, `empty` | Apps by desktop id (without `apps`: every app the launcher shows). `layout` is `grid` or `list`, `group` is `none`, `category` or `alpha`. With `reorder`, they can be dragged into another order. `menu` adds entries to an app's right-click menu, each shown `always`, or only for apps that are (`marked`) or aren't (`unmarked`) in `marked`. `empty` is shown when there are none |
| `rows` | `id`, `rows`, `empty` | Rows in the form of the item's `menu` |
| `choice` | `id`, `options` (`id`, `label`), `value` | Up to six buttons side by side, one chosen |
| `text` | `text`, `quiet` | A line of text |
| `scroll` | `body` | Nodes that scroll, filling the room that's left |
| `strip` | `items` | A row along the bottom, for `user` and `power` |
| `user` | | Your picture and name |
| `power` | `actions` | Buttons for `lock`, `suspend`, `logout`, `restart`, `shutdown`, the ones this computer offers. Each asks for a second click before it ends the session, as the power menu does, and the shell does it: the plugin is never asked |

A node of a kind the shell doesn't know is left out, so a newer plugin still shows. What you do
in the popup is told to the plugin as a `view` event, with the node's `id` and an `action`:

| `action` | With | When |
| --- | --- | --- |
| `launch` | `app` | An app was opened (the shell has already started it) |
| `click` | `value`: a row's `id` (none for a section's button) | A button or row was chosen |
| `choose` | `value` | Another option of a `choice` |
| `move` | `app`, `to` (its new place, from 0) | An app was dragged in a `reorder` node |
| `menu` | `value` (the entry's `id`), `app` | One of the node's `menu` entries |
| `back` | | Esc, with `back` set |

What's typed in the search stays with the shell: the plugin is told what was chosen, never the
keys. The plugin answers with a new `popup` when it wants the popup to change. When the popup opens,
the plugin is told `{"event":"popup","open":true}`.

### Entries in the shell's menus

`slots` puts entries in the shell's own menus. Choosing one tells the plugin
`{"event":"slot","menu":"…","id":"…"}`, with `app` in an app's menu.

```json
{"slots":[{"menu":"app","id":"pin","label":"Pin to Start","except":["firefox"]},
          {"menu":"rivet","under":"Start Menu","id":"open","label":"Open Start"}]}
```

| `menu` | Where |
| --- | --- |
| `app` | An app's right-click menu in the launcher, the dock and other plugins' popups. `only` and `except` (lists of desktop ids) choose the apps it shows for |

A plugin's entries come after the shell's own and show with its name after them,
`Shut Down (Weather)`, so none passes for the shell's; only the plugins that come with the shell
go without. A label (and `under`) is cut at 60 characters.
| `rivet` | The Rivet menu of the panel's App Menu item; entries with the same `under` make a submenu |
| `power` | The power menu, in its List style |

Each list replaces the one before; `"slots":[]` takes them all away. At most 40.

### Calls

A stream plugin asks the shell for something with a line of its own:
`{"call":"recent","id":7}`. The answer comes on its input, with the same `id` as `reply`:
`{"reply":7,"call":"recent","files":[…],"apps":[…]}`. Every call is answered, with `error` when
it can't be done: `no-such-call` for a call this shell doesn't have, `not-permitted` for one its
`permissions=` doesn't allow. A plugin has at most 32 calls waiting for their answers; more are
answered `busy`, and once it has as many `busy` answers unread too, dropped. Read your input.

| Call | Permission | With | Answer |
| --- | --- | --- | --- |
| `apps` | `apps` | | `apps`: each app's `id`, `name`, `icon`, `categories` and `hidden` (left out of the launcher) |
| `launch` | `launch` | `app` (a desktop id), or `path` (a document or folder, opened in its app; never a program, script or `.desktop` file) | |
| `pins` | `pins` | | `pins`: the dock's pinned apps, in order |
| `pin`, `unpin` | `pins` | `app` | Pinned to the dock, or taken off it |
| `recent` | `recent` | | `files` (`path`, `name`, `icon`) from the desktop's history and `apps` started from the shell, newest first |
| `user` | `user` | | `name`, `login`, `avatar` (a picture's path, or empty) |
| `power` | `power` | `action`: `lock`, `suspend`, `logout`, `restart`, `shutdown` | Lock and suspend happen at once. Logging out, restarting and shutting down open the power menu asking the person, always (`"asked":true`): the plugin never ends the session itself. `not-offered` where the power menu doesn't offer it, with its checks |
| `open`, `close` | | | Opens or closes the plugin's popup |
| `key` | `keys` | `keys`: `Super`, or empty | On Softcore, tapping Super on its own opens the plugin's popup (empty: no longer). `not-softcore` elsewhere, `bad-id` for a plugin whose folder's name isn't small letters, digits, `-` and `_`. Softcore keeps a Super binding someone else set |

`rivet-shell msg plugin ID [open|close|toggle]` does the same from a terminal or a key binding
(`toggle` when left out).

The Start Menu that comes with the shell is an API 2 plugin: its program is
`rivet-shell start-menu`, and its `plugin.conf` is in `data/plugins/start-menu`.

## Installing one

In Settings, Plugins, Get Plugins lists every plugin you can install: the official ones (Disk Space, which comes
with the shell, and Rivetsoft's in the list) and the ones other people have shared, with a switch
between the two. An app's plugin is offered once its app is installed; one you already have says
which app it needs (Needs Rivet Notes) until that app is back. Install puts a shared one in your
plugins folder, and it stays off until you turn it on. One you installed has Remove
and, when the list has a newer version, Update. From a terminal:

```sh
rivet-shell plugin available            # the shared plugins
rivet-shell plugin install weather      # one of them, by its id
rivet-shell plugin install ./weather-1.0.tar.gz   # or an archive, a plugin's folder, or an address
rivet-shell plugin list                 # what's installed, and whether it's on
rivet-shell plugin remove weather
```

Removing a plugin deletes its folder and keeps your settings for it.

The shell installs the newest release in the list that runs on your version of the shell. If a
release turns out to be harmful, Rivetsoft revokes it: the shell turns it off and keeps it off,
Settings, Plugins says why on its row, and `rivet-shell plugin list` says revoked. You can still
remove it, or update to a release that isn't revoked. The shell checks for revoked plugins
shortly after it starts and every six hours, while you have a plugin that didn't come with the
shell.

Up to 0.6, the shell came with 1Password and the app plugins for Bookmarks, Calendar, Color,
Contacts, Edit, FTP, Mail, Notes and Recap. From 0.7 they're in the list, in
[rivetsoft/plugins](https://github.com/rivetsoft/plugins/tree/main/shell/plugins). If one was
turned on when you upgrade, the shell keeps the copy the older shell left, so it keeps working
offline too, and installs the list's release in its place once it can reach the list.

## Sharing a plugin

The list is [`shell/registry.json`](https://github.com/rivetsoft/plugins/blob/main/shell/registry.json)
in [rivetsoft/plugins](https://github.com/rivetsoft/plugins), where plugins for Rivetsoft's apps are
submitted. A plugin is added to it by a pull request, and so is each update. Rivetsoft reviews and
approves every listing and every update before it's merged. Get Plugins has no ratings.

**1. An archive.** Publish a `.tar.gz` of the plugin at an `https` address, such as a release on
your repository:

- It holds the plugin's folder (or its files at the top), with `plugin.conf` in it. Links inside
  it may only point inside the plugin's own folder, and it can be at most 32 MB.
- `version=` in its `plugin.conf` is the version you list.
- Note its SHA-256, as `sha256sum` prints it.

**2. A listing.** Open a pull request on rivetsoft/plugins that adds the plugin to
`shell/registry.json`:

```json
{
  "id": "weather",
  "name": "Weather",
  "description": "Today's forecast on the panel, and the week in its menu.",
  "author": "Your Name",
  "homepage": "https://github.com/you/rivet-weather",
  "license": "MIT",
  "releases": [
    {
      "version": "1.0",
      "download": "https://github.com/you/rivet-weather/releases/download/v1.0/weather-1.0.tar.gz",
      "sha256": "the archive's SHA-256",
      "min_version": "0.7.0"
    }
  ]
}
```

- `id` is the folder the plugin is installed as: small letters, digits, `-` and `_`. It can't be
  the id of a plugin that comes with the shell.
- `homepage` is an `https` address where the source can be read.
- `license` is the plugin's open-source license, as an SPDX expression such as `MIT` or
  `GPL-3.0-or-later`. A plugin needs one to be listed.
- `releases` lists every release, newest first. `version` is the same text as `version=` in that
  archive's `plugin.conf`, and the shell refuses a download that doesn't match `sha256`.
- `min_version` is optional: the oldest Rivet Shell the release runs on. The shell installs the
  newest release it can run, and leaves the plugin out of Get Plugins when there's none.
- The pull request's check reads your listing and downloads with the shell's rules.
  [Its README](https://github.com/rivetsoft/plugins/blob/main/shell/README.md) has the details,
  and [CONTRIBUTING](https://github.com/rivetsoft/plugins/blob/main/CONTRIBUTING.md) what a review
  looks for.

**Updating.** Publish the new archive, then open a pull request that adds its release at the top
of `releases`. Once it's merged, people who have the plugin see Update in Settings.

**Revoked versions.** When a version turns out to be bad, it goes on
[`shell/revoked.json`](https://github.com/rivetsoft/plugins/blob/main/shell/revoked.json), beside
the list, with the reason. The shell won't offer it, and turns it off where it's installed: in
Settings, Plugins it stays off, with the reason on its row, while that version is revoked. Remove
still works. Plugins that come with the shell are never revoked.

To try a listing before proposing it, point the shell at a list of your own; a list read from a
file may name files on your computer with `file://`:

```sh
RIVET_SHELL_REGISTRY=./my-registry.json rivet-shell plugin install weather
```

The shell reads a `revoked.json` beside that file when there is one.

## Hooks

In Settings, Plugins, Hooks, or the settings file (`~/.config/rivet-shell/settings`):

```ini
hook.lock=playerctl pause
hook.wallpaper=notify-send "New wallpaper" "$RIVET_PATH"
hook.idle=[ "$RIVET_STAGE" = screen-off ] && openrgb --profile off
```

Each is a shell line, run when its event happens.

## Examples

[1Password](https://github.com/rivetsoft/plugins/tree/main/shell/plugins/1password) is a stream plugin in Python: items under `@1p`, and choosing one copies its password. It's in the list.

`data/plugins/disk` (Disk Space), the one that comes with the shell, is a stream plugin in bash, about fifty lines: free space on
the panel, turning orange and red as the disk fills; a menu of every disk, which opens the one
clicked; one notification when it's nearly full; and a refresh when the screen is unlocked.
Copy its folder into `~/.local/share/rivet-shell/plugins/` under another name to start your own.

The official app plugins are in the list, in
[rivetsoft/plugins](https://github.com/rivetsoft/plugins/tree/main/shell/plugins), and each one
runs only where its app is installed (`requires=`).

Notes is only a `plugin.conf`: its program is another app, Rivet Notes
(`exec=rivet-notes shell-plugin`; a program beside the shell's own is found before the ones on
`PATH`). It uses the rest of what's here: a setting for the vault, a menu with headings and
tasks' boxes, a badge and a notification when something is due today, and a New Note entry in
the launcher (and under `@notes`, every note by name). Its source is
`apps/rivet-notes/src/shell.rs`.

FTP is Rivet FTP's (`exec=rivet-ftp shell-plugin`,
`apps/rivet-ftp/src/shell.rs`), about a hundred lines: the saved connections in the item's menu
under their groups and in the launcher (`@ftp`), each opening a new Rivet FTP window connected
to it.

Edit is Rivet Edit's (`exec=rivet-edit shell-plugin`,
`apps/rivet-edit/src/shell.rs`): the five folders opened most recently in the item's menu and
in the launcher (`@edit`), each opening in a new Rivet Edit window.

Bookmarks is Rivet Bookmarks' (`exec=rivet-bookmarks shell-plugin`,
`apps/rivet-bookmarks/src/shell.rs`): a row for each group in the item's menu, each opening to its
links with `menu`, and every link under `@bookmarks` with `scoped` entries, each opening in the
default browser.

Mail is Rivet Mail's (`exec=rivet-mail shell-plugin`,
`apps/rivet-mail/src/shell.rs`): the inboxes' unread count as the item's text, the newest unread
messages in its menu, and in the launcher Write a Message and, under `@mail` with `scoped`
entries, every recent message by subject and sender, each opening its conversation in Rivet Mail.

Calendar is Rivet Calendar's (`exec=rivet-calendar shell-plugin`,
`apps/rivet-calendar/src/shell.rs`): no item on the panel. It's told which month the panel's
calendar shows (`events=month`) and answers with `events`, so the days with events get a dot in
their calendar's color and a day's events are listed under the calendar.

Color is Rivet Color's (`exec=rivet-color shell-plugin`,
`apps/rivet-color/src/shell.rs`): the color picked last as the item's icon, a picture it draws
itself, with a setting that shows its code beside it; a menu that picks a new one and copies
recent ones; and `@color`, a `query` entry that copies any color typed in.

Contacts is Rivet Contacts' (`exec=rivet-contacts shell-plugin`,
`apps/rivet-contacts/src/shell.rs`): everyone in the address books under `@contacts`, each
opening in Rivet Contacts.

Recap is Rivet Recap's (`exec=rivet-recap shell-plugin`,
`apps/rivet-recap/src/shell.rs`): a recording light on the panel while a meeting records, with
Stop Recording in its menu, and Record under `@recap` in the launcher.
