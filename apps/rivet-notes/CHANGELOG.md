# Changelog

## 0.5.0

- Rivet Cloud, the server you host yourself, is early and not released yet: the features below that use it need a server built from source or its edge image.
- **Rivet Cloud**: pair this computer with your own Rivet Cloud server on the Rivet Cloud page of
  Preferences, then turn on sync for a vault, or Sync vaults for all of them, and it stays the same
  on every paired computer and in the server's phone app. Notes sync a few seconds after you save
  and every few seconds while the window is open. A note changed on two devices is merged, even
  when both added lines at the same place; only when both changed the same lines is yours kept
  beside it as a conflict copy. A note removed on another device goes to this computer's Trash, and
  a vault you don't turn on never leaves the computer. Sync settings carries Notes' look, fonts and
  editor choices to every paired computer too. A cloud icon in the status bar shows how the open
  vault last synced, with Sync Now. If the server moves, Change Address… keeps the pairing, and
  Forget This Server… works even when the old server is gone.
- **Rivet memories as a vault.** When Riveting is on this computer, or your Rivets are on Rivet
  Cloud, Notes asks once whether to add your Rivets' memories as a vault called Rivet memories;
  Don't Add is remembered, and Add Rivet Memories on the Vaults page of Preferences adds it later.
  Each Rivet's and each room's memory is a note there, and a Rivet reads what you change on its
  next turn. A line you write anywhere in the file is a line the Rivet remembers, lines under a
  Pinned heading stay pinned, and properties you add, such as tags, stay when the Rivet next writes
  the note. A memory you make longer than 4 KB keeps every line, but its Rivet adds nothing more to
  it until you or the Rivet take lines out, and the note says so.
- **Vaults shared with you.** When someone on your Rivet Cloud server shares a vault with you, it
  shows under Shared with me on the Vaults page of Preferences. Choose Add to Notes and it syncs
  like your own. In a vault shared to read, a note you change keeps the server's copy and saves
  yours beside it on this computer only. If they stop sharing, sync stops and your copy stays.
- The View menu and the hamburger menu say Menu Bar, and the todo panel's buttons are Edit Text and Make Plain Todo.
- **Tick todos from the keyboard**: on the Todos page, Space ticks the task that has the keyboard,
  and on the board Left and Right move its card to the next column.
- **Open Folder as Vault** shows Rivet's own folder picker when the desktop has none, in place
  of a field to type the folder in.
- **Modern or Retro**: Rivet Notes follows the desktop's style, chosen in Rivet Shell's settings, and
  Preferences → Appearance → Style can keep it Modern or Retro on its own. Retro draws the quick panel,
  Preferences, menus, buttons and selected items with square 4 px corners, quiet ink outlines and hard
  shadows, as on Rivet's website, with full ink for what you choose, press or point at. For full ink
  everywhere, set Retro to Loud on the Appearance page of Rivet Shell's settings.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.
- Preferences and the other windows inside Rivet Notes stand out from the app behind them in every color scheme.
- **Choose which vaults AI can read.** For each vault that syncs with Rivet Cloud, the Vaults page in Preferences has AI can read it, and a vault AI can't read is tagged Hidden from AI. The Rivet Cloud page has Allow AI providers to access my data, which sets every vault at once. Vaults are hidden from AI until you turn them on. Your Rivets always read the Rivet memories vault, and AI agents never do.
- Checkbox items are called todos everywhere in Rivet Notes: the Todos page, the menus, the panel and its notifications.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.
- **The text menu works on what you selected.** Copy and Cut in the right-click menu now copy the selected text, and Paste and Delete replace it, instead of the selection being dropped when you click the menu.
- A note changed on two devices can be resolved in Notes. The sync popover lists each one with a Resolve button, and the note shows a banner. Resolve puts the two versions side by side with the parts that differ marked: keep one, keep both, or tick the parts to keep from each.
- When the two versions are the same, or one has everything in the other, Resolve settles it at once, and Resolve All does that for every such note.
- Nothing is lost by resolving: what isn't kept goes to the Trash, Undo puts both versions back, and the result syncs to your other devices.
- **Your desktop's colors on the web.** While this computer is paired with Rivet Cloud, Rivet Notes sends the desktop's colors to your server when they change, so the web app and your phone can follow them (Preferences, Look, "Follow NAME's Desktop"). Only the colors are sent, and nothing is sent from a computer that isn't paired.
- **Tools for AI assistants.** `rivet-notes mcp` lets an assistant list your vaults, search them by words or tag, read and write notes, and check or uncheck todos, with no window open.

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
