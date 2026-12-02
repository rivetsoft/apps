# Changelog

## Unreleased

- **When your Rivet Cloud server moves.** Rivet Cloud in Preferences has Change Address…: type the server's new
  address and this computer checks it's the same server, then uses it, staying paired and
  sending nothing again. Synced vaults carry on at the new address. When the server sends requests on to a new address, you're
  offered the switch instead of it being followed quietly, and a plain http address is flagged.
- **Rivet memories as a vault.** When Riveting is on this computer, Notes asks once whether to add
  your Rivets' memories as a vault called Rivet memories; Don't Add is remembered, and Add Rivet
  Memories on the Vaults page of Preferences adds it later. Each Rivet's and each room's memory is
  a note there, and a Rivet reads what you change on its next turn. A line you write anywhere in
  the file is a line the Rivet remembers, and lines under a Pinned heading stay pinned.
  Properties you add to a memory note are skipped, and go when the Rivet next writes the file.
  A memory you make longer than 4 KB keeps every line, but its Rivet adds nothing more to it
  until you or the Rivet take lines out.
- **Vaults shared with you.** When someone on your Rivet Cloud server shares a vault with you, it
  shows under Shared with me on the Vaults page of Preferences. Choose Add to Notes and it syncs
  like your own. In a vault shared to read, a note you change keeps the server's copy and saves
  yours beside it on this computer only. If they stop sharing, sync stops and your copy stays.
- **Sync settings with Rivet Cloud**: on Preferences → Vaults, turn on Sync settings with Rivet Cloud
  once the computer is paired, and Notes' look, fonts and editor choices follow you to every paired
  computer. Vaults and the sidebar's panels stay on each computer. Turning it on takes the settings
  already on the server.
- **Sync vaults with Rivet Cloud.** Pair this computer with your own Rivet Cloud server on the
  Vaults page of Preferences, then turn on Sync with Rivet Cloud for a vault, and it stays the same
  on every paired computer and in the server's phone app. Notes sync a few seconds after you save
  and every few seconds while the window is open. When a note changed on two devices before they
  synced, the two are merged when they changed different lines. When they changed the same lines,
  both copies are kept: the other device's stays as the note, and yours is saved beside it as
  "Note (conflict, Laptop, date).md". A note removed on another device goes to this computer's
  Trash. A vault you don't turn on never leaves the computer, and its folder doesn't change.
- In the Retro style, outlines are a stronger version of the text color, tinted by your colors, instead of gray: bright in dark mode and deep in light mode.
- The View menu and the hamburger menu say Menu Bar, and the todo panel's buttons are Edit Text and Make Plain Todo.
- **Tick todos from the keyboard**: on the Todos page, Space ticks the task that has the keyboard,
  and on the board Left and Right move its card to the next column.
- In the Retro style, the quick panel, in-app windows and menus have square 4 px corners and ink outlines, like the rest of the desktop.
- **Open Folder as Vault** shows Rivet's own folder picker when the desktop has none, in place
  of a field to type the folder in.
- **Modern or Retro**: Notes follows the desktop's style, chosen in Rivet Shell's settings, and
  Preferences → Appearance → Style can keep it Modern or Retro on its own. Retro draws windows, menus and controls with ink outlines and hard shadows, as on Rivet's
  website, with 4 px corners on buttons and selected items in solid colors outlined in ink.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.

## 0.4.2

- An idle window follows desktop color changes right away.

## 0.4.1

- **A new icon**: a yellow notepad on spiral rings, in place of the folder, drawn in the website's colors with a plum outline and a hard shadow.
- **Return in a question presses the highlighted button**: Move to Trash and Keep Mine answer
  to Return. Tab moves between the buttons, and Return on Cancel cancels.
- Rivet Notes no longer closes with a crash report when a note has an ellipsis (…), an
  accented letter, an emoji or any other letter outside plain English.

## 0.4.0

- **Paste a picture into a note**: a picture copied from a screenshot tool or a browser is saved
  in the attachments folder and shown where the cursor is. Picture files copied in a file manager
  are added the same way.
- **Crash reports**: if Rivet Notes closes unexpectedly, a report is saved on your computer and
  shown the next time it starts, with personal details left out. Nothing is sent unless you
  choose Report on GitHub, which opens an issue for you to check and send.
- A new icon in Rivet's pink, to match the rest of the apps and the website.
- **Open Folder as Vault uses your desktop's folder picker**, so you choose a folder that
  exists instead of typing its path. Typing a path is still there for desktops without a picker.

## 0.3.0

- Rivet Shell's Notes plugin: open tasks and the latest notes on the panel, New Note in the
  launcher (and `@notes` to find a note by name), and a notice when something is due today (turn it on in the shell's Settings,
  Plugins).
- `rivet-notes FOLDER --note PATH` opens the window on a note, and `rivet-notes new [--vault
  FOLDER] [TITLE]` makes a note and opens it.

## 0.2.0

- Code blocks take Rivet's own code colors (a color for keywords, strings, numbers, functions
  and types), leaning toward your desktop's colors and accent, the same as Rivet Edit and Rivet
  Terminal: distinct, familiar colors that still sit in your theme.

## 0.1.0

The first version.

- Vaults: any folder of Markdown notes; switch between them from the menu.
- Live and Source editing modes, and a reading view (Ctrl+Space).
- Typed properties from the frontmatter, with a calendar for dates.
- Links between notes (`[[Note]]`), backlinks in Peek, links kept up to date on rename.
- Folders and tags in the sidebar (tabs or stacked), with faint tree guides; drag notes between folders.
- Slash menu, line dragging, a formatting bar over selections, Markdown shortcuts (Ctrl+B and more).
- Quick Open (Ctrl+P) and Quick Actions (Shift+Ctrl+P).
- Attachments: files dropped on a note are copied into the vault and linked; pictures show in place.
- Modules: Daily notes (Ctrl+D) and Super todos, with a Todos page as a list or a board.
- Peek (F11): display, links, file details and dates; the Todos page has its own.
- Follows the desktop's colors, fonts and icon theme; Rivet's own icon kit by default.
- `--install-desktop-entry` adds Rivet Notes to the app launcher.
