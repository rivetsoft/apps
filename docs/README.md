# Documentation

These pages are the project's wiki. They're kept in the repository so they change in the same
commits as the code. Each page is one plain Markdown file, so it can also be copied into a
GitHub wiki; links into the code (`../…`) would then need to become full GitHub links.

[Rivet Apps](../README.md) is the front page: the apps, their status, and how to install them.
[How the Rivet apps fit together](ecosystem.md) explains how they share code, files and messages,
and names the crate behind each part of an app's window.

## Building and releasing

- [Development](development.md): building, checking, releasing, and the repository layout
- [Releasing](releasing.md): from a changelog to a download in Rivet Manager and on the website
- [Rivet on Arch Linux](arch.md): the apps as pacman packages, and the repository they make
- [From alpha to stable](stability.md): the bar an app meets to be stable, and how to promote it
- [Shared crates](shared-crates.md): which code the apps share, and the order of the move
- [The rivet command](cli.md): `rivet new`, `dev`, `check`, `shot`, `bundle` and `release`
- [Making a new app](new-app.md): `rivet new`, `rivet check` and the rivet-app skill
- [Components](components.md): every shared part, drawn, with the call that draws it
- [Keyboard shortcuts](keyboard.md): the standard keymap, each app's exceptions, and how an app declares its keys
- [Icons](icons.md): every icon by name, with the call that draws it
- [Glass](glass.md): the third style, its look-file keys, and how text stays readable on it

## Rivet Shell (alpha)

- [README](../apps/rivet-shell/README.md): running it, starting it with your session, what it needs
- [Plugins](../apps/rivet-shell/PLUGINS.md): the plugin API
- [Qt apps](qt-apps.md): how Qt apps get the desktop's colors through qt6ct, and what Ladybird follows

## Rivet Files (stable)

- [README](../apps/rivet-files/README.md): features, install, shortcuts, performance and developer notes
- [Changelog](../apps/rivet-files/CHANGELOG.md)
- [Packaging](../apps/rivet-files/packaging/README.md): Flatpak, AppImage and the AUR recipes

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
- [Calendar and mail accounts](calendar-accounts.md): Rivet's Google and Microsoft client IDs, and what each provider asks before publishing

## Rivet Bookmarks (not released yet)

- [Rivet Bookmarks](../apps/rivet-bookmarks/README.md): the bookmarks file, the start page and its port, browsers' home pages, importing a browser's bookmarks, and the shell plugin
