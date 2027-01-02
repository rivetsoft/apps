<img src="data/rivet-notes.svg" width="96" alt="Rivet Notes icon">

# Rivet Notes

Part of [Rivetsoft Apps](../../README.md).

> **Released.** Rivet Notes has stable releases; every version is on the
> [releases page](https://rivetsoft.org/releases/?app=notes).

<!-- copy:lead -->
**Jot it down before you forget it. Again.** Markdown notes in plain folders any other app can open. Live editing, links both ways, tags, daily notes and a todos list or board.
<!-- /copy:lead -->

A vault is any folder of `.md` files, so there's nothing to import and nothing locked in; any other Markdown app can open the same notes.

![Rivet Notes in live mode, with Peek open](../../docs/screenshots/notes-live-wide.png)

![A chart code block drawn as bars by the Bar Charts example plugin](../../docs/screenshots/notes-chart-wide.png)

## Features

- **Live mode**: write Markdown, see it rendered on every line but the one you're on. Or
  **Source** mode for the Markdown as written, colored. Ctrl+Space shows the whole note rendered.
- **Properties** from the frontmatter, typed (text, number, checkbox, date, list, tags, link).
- **Links between notes** with `[[Note]]`; Peek lists the backlinks. Renaming a note updates
  the links to it.
- **Folders and tags** in the sidebar, as tabs or stacked; drag notes between folders.
- **Slash menu** (`/`) for headings, lists, todos, code and more; **drag lines** by their handle.
- **Quick Open** (Ctrl+P) and **Quick Actions** (Shift+Ctrl+P).
- **Zen mode** (F12): just the note, full screen, centered; the top edge brings back a bar to leave.
- **Templates**: plain notes in a `Templates` folder. Make a note from one (Ctrl+Alt+N), drop
  one into the open note (Shift+Ctrl+I) or give daily notes one. They read Obsidian's
  `{{date}}`, `{{time}}` and `{{title}}`, plus any property (`docs/templates.md`).
- **Pictures and attachments**: drop files on a note; pictures show in place.
- **Modules**: **Daily notes** (Ctrl+D), **Super todos**: todos with a due date, priority
  and progress, rolled up on a Todos page as a list or a board, and **Journal blocks** (off by
  default).
- **Rivet memories**: where Riveting is on the computer, Notes asks once whether to add its
  memory folder as a vault (or add it on the Vaults page of Preferences). Each Rivet's and each
  room's memory is a note, and a Rivet reads what you change on its next turn.
- **Journal blocks: long form and short form in one note.** Most editors make you pick a page
  or an outliner. Here a note can be a paragraph, a few bullets, back to prose, then another
  block. Bullets fold, move and indent with the outliner's keys, carry bullet-journal
  signifiers (`- [>]` migrated, `- [o]` event…) and take a link of their own
  (`[[Note#^id]]`), all in plain Markdown that Obsidian and GitHub read as a list. Folds stay
  out of the file. Off by default; turn it on in Preferences → Modules.
- Follows your desktop's colors, fonts and icon theme; light or dark.

<table>
  <tr>
    <td><img src="../../docs/screenshots/notes-todos-board-wide.png" alt="The Todos page as a board"></td>
    <td><img src="../../docs/screenshots/notes-todos-list-wide.png" alt="The Todos page as a list, in the light theme"></td>
  </tr>
  <tr>
    <td><img src="../../docs/screenshots/notes-reading-wide.png" alt="The reading view"></td>
    <td><img src="../../docs/screenshots/notes-source-wide.png" alt="Source mode, in the light theme"></td>
  </tr>
  <tr>
    <td><img src="../../docs/screenshots/notes-journal-wide.png" alt="A daily note with prose and journal blocks, with signifiers"></td>
    <td><img src="../../docs/screenshots/notes-journal-folded-wide.png" alt="The same note with two bullets folded, in the light theme"></td>
  </tr>
  <tr>
    <td><img src="../../docs/screenshots/notes-journal-link-wide.png" alt="A link to a bullet landing on it, lit up"></td>
    <td><img src="../../docs/screenshots/notes-journal-source-wide.png" alt="The same note as plain Markdown, in Source mode"></td>
  </tr>
  <tr>
    <td><img src="../../docs/screenshots/notes-slash-wide.png" alt="The slash menu"></td>
    <td><img src="../../docs/screenshots/notes-quick-open-wide.png" alt="Quick Open"></td>
  </tr>
</table>

More in [Rivet Notes](../../docs/rivet-notes.md) (every feature and key) and the
[changelog](CHANGELOG.md).

## Install

Download `rivet-notes-0.1.0-x86_64-linux.tar.gz` from the Rivet Notes release on the
[Releases page](https://github.com/rivetsoft/apps/releases) (tag `rivet-notes-v0.1.0`), then:

```sh
tar xzf rivet-notes-0.1.0-x86_64-linux.tar.gz
cd rivet-notes-0.1.0-x86_64-linux
./install.sh          # rivet-notes in ~/.local/bin, and Rivet Notes in your app launcher
```

The program is linked against glibc 2.31, so it doesn't need a recent system; the window needs
the same few libraries as Rivet Files ([the list](../rivet-files/README.md#libraries-the-window-needs)).
From a source checkout, `utilities/rivet-dev install notes` does the same.

## Build and run

```sh
cargo build --release -p rivet-notes
./target/release/rivet-notes [VAULT]               # the window
./target/release/rivet-notes tags [VAULT]          # list a vault's tags
./target/release/rivet-notes mcp                   # tools for AI assistants, no window
utilities/rivet-dev install notes                      # into ~/.local/bin and the app launcher
```

`rivet-notes mcp` is a tool server for AI assistants (MCP, over standard input and output): list
the vaults, search them, read and write notes, and check or uncheck todos. It opens no window, so
it works with no display.

`rivet-notes mcp --all` also offers the tools of your other Rivetsoft apps that have them. The AI
Tools page in Preferences has a switch for each tool and for Ask first, and it copies the lines your
AI app's settings need.

Screenshots come from a throwaway demo vault: `utilities/rivet-dev notes-screenshots`.
