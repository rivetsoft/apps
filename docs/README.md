# Documentation

These pages are the project's wiki. They're kept in the repository so they change in the same
commits as the code. Each page is one plain Markdown file, so it can also be copied into a
GitHub wiki; links into the code (`../…`) would then need to become full GitHub links.

[Rivetsoft Apps](../README.md) is the front page: the apps, their status, and how to install them.
[How Rivetsoft's apps fit together](ecosystem.md) explains how they share code, files and messages,
and names the crate behind each part of an app's window.

## Building and releasing

- [Development](development.md): building, checking, releasing, and the repository layout
- [Releasing](releasing.md): from a changelog to a download in Rivet Manager and on the website
- [The catalog of apps](catalog.md): what Rivet Manager and rivet-tui fetch, how it's published and signed
- [Signed downloads](signed-downloads.md): how each download's sum is signed and checked, and how to turn it on
- [Rivetsoft on Arch Linux](arch.md): the apps as pacman packages, and the repository they make
- [Rivetsoft on Fedora](fedora.md): the apps and the whole desktop as RPMs built on COPR, and how the specs are kept up to date
- [Rivetsoft on Debian, Ubuntu and openSUSE](obs.md): the apps and the whole desktop built on the openSUSE Build Service, and how the packages get there
- [System updates](system-updates.md): where Rivet Manager and rivet-tui update the system itself (Rivet Mixtape), and how they stay out of the way elsewhere
- [From alpha to stable](stability.md): the bar an app meets to be stable, and how to promote it
- [Shared crates](shared-crates.md): which code the apps share, and the order of the move
- [The rivet-build command](cli.md): `rivet-build new`, `dev`, `check`, `shot`, `bundle` and `release`
- [Making a new app](new-app.md): `rivet-build new`, `rivet-build check` and the rivet-app skill
- [Components](components.md): every shared part, drawn, with the call that draws it
- [Keyboard shortcuts](keyboard.md): the standard keymap, each app's exceptions, and how an app declares its keys
- [Icons](icons.md): every icon by name, with the call that draws it
- [Glass](glass.md): the third style, its look-file keys, and how text stays readable on it
- [Aged Beige](aged-beige.md): the fourth style, an homage to late-1990s desktops, and the hooks for drawing in it
- [Accessibility](accessibility.md): the rule every hand-drawn control follows so screen readers and the keyboard alone can use it
- [App tools](app-tools.md): how every app offers tools to AI assistants, and the Preferences page where a person decides what they may use
- [Plugins for the apps](extensions.md): what a plugin can add to Notes, Edit, Files and the shell, how its program runs, its permissions, and how plugins are listed and installed
- [App actions](app-actions.md): the earlier design for letting AI work inside a running app, superseded in part by app tools
- [Copy](copy.md): one source for every app's public words, and the command that writes the rest from it
- [Finding files](search.md): the launcher's file results: the indexer's helper process, what it reads and never reads, the index, its budget and its numbers
- [Memory](memory.md): what every app does about memory, from returning freed memory to the thumbnail cache
- [Performance](performance.md): startup, idle and frame times on a small laptop, what was slow and what is left
- [Launch tests on stock distros](testing.md): installing and opening Rivetsoft on clean distributions, outside pull-request CI
- [User guide backlog](guide-backlog.md): the full explanations cut from the apps, waiting to become user docs

## Rivet Shell (alpha)

- [README](../apps/rivet-shell/README.md): running it, starting it with your session, what it needs
- [Plugins](../apps/rivet-shell/PLUGINS.md): the plugin API
- [Qt apps](qt-apps.md): how Qt apps get the desktop's colors through qt6ct, and what Ladybird follows
- [The app menu](app-menu.md): the focused window's menus on the panel, and how apps hide their own menu bars while it is there
- [Panel lines](shell-panels.md): reading or writing a panel's line in the shell settings file by hand
- [Saved setups](shell-profiles.md): a named snapshot of the shell setup, to back up or use on another computer

## Rivet Files (stable)

- [README](../apps/rivet-files/README.md): features, install, shortcuts, performance and developer notes
- [Changelog](../apps/rivet-files/CHANGELOG.md)
- [Packaging](../apps/rivet-files/packaging/README.md): AppImage and the AUR recipes

## Rivet FTP (alpha)

- [Rivet FTP](rivet-ftp.md): what it is, how it should work, and the plan
- [Feature checklist](rivet-ftp-parity.md): what a mature transfer client has, and what's done
- [Command line](../apps/rivet-ftp/README.md): saved connections, `ssh` and `sftp`

## Rivet Notes (stable)

- [Rivet Notes](rivet-notes.md): vaults, frontmatter, folders and tags
- [README](../apps/rivet-notes/README.md): build and run

## Rivet Edit (stable)

- [Rivet Edit](rivet-edit.md): workspaces, tree-sitter highlighting, Go to File and Commands
- [README](../apps/rivet-edit/README.md): keys, build and run

## Rivet Terminal (stable)

- [Rivet Terminal](../apps/rivet-terminal/README.md): keys, build and run

## Rivet Manager (stable)

- [Rivet Manager](../apps/rivet-manager/README.md): installing and updating the apps

## Rivet Snip (alpha)

- [Rivet Snip](../apps/rivet-snip/README.md): clipping and marking up screenshots, and handing it a picture from a compositor

## Rivet Color (alpha)

- [Rivet Color](../apps/rivet-color/README.md): picking, the shell plugin, key bindings and where colors are kept

## Rivet Cinema (alpha)

- [Rivet Cinema](../apps/rivet-cinema/README.md): playing, the queue, keys, Keep on Top's compositor rules, and the libmpv it plays through
- [Changelog](../apps/rivet-cinema/CHANGELOG.md)

## Rivet Mail (not released yet)

- [Rivet Recap](recap.md): recording meetings through PipeWire, with no bot, into a Rivet Notes vault
- [Rivet Mail](mail.md): the design, the accounts, the protocols, the cache, and the plan
- [README](../apps/rivet-mail/README.md): features, keys, build and run
- [Calendar and mail accounts](calendar-accounts.md): Rivetsoft's Google and Microsoft client IDs, and what each provider asks before publishing

## Rivet Bookmarks (not released yet)

- [Rivet Bookmarks](../apps/rivet-bookmarks/README.md): the bookmarks file, the start page and its port, browsers' home pages, importing a browser's bookmarks, and the shell plugin

## Rivet Contacts (not released yet)

- [Rivet Contacts](contacts.md): the address book design, people kept as vCard files that Mail and Calendar read
