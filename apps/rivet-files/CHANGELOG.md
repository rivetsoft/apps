# Changelog

## 0.18.0

- **The icon loses its sparkle.** The little yellow star at the corner of the folder is gone, in both the Retro and Modern icons.
- **One line for the AI tools in Rivetsoft's apps.** `rivet-files mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Preferences copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.
- **Your comments stay put.** Rivet Files keeps the comments and blank lines you write in its settings file when it saves. Saving used to throw them out.
- **No false crash window.** Rivet Files no longer says it closed unexpectedly when its `--help` or `--version` output isn't read, as in `rivet-files --help | true`.

## 0.17.1

- Releases no longer come with a Flatpak. If you installed one, it still works but won't get updates: switch to the AppImage, the archive, or the Arch or Fedora package. Your settings, bookmarks and Trash stay where they are.

## 0.17.0

- The style choice in Preferences wraps onto a second row in a narrow window instead of being cut off.
- Stopping a copy or a move to another drive takes away the folder it was partway through, instead of leaving half of it under the folder's own name, and no longer reports the stop as something that went wrong.
- A file whose copy fails partway, on a full disk or a drive pulled out, no longer leaves a cut-off file under its name.
- Cancel now stops an undo of a move too.
- A copy keeps the modified date of what it was copied from, folders included, instead of the moment it was copied. Moving to another drive, moving to the Trash from another drive and putting back from it keep their dates too, so photos moved to a USB stick still sort by date.
- Empty Trash now says which items it couldn't delete and why, and leaves them able to be put back, instead of leaving them behind without a word. Folders that can't be written to, such as a package cache or a copy from a CD, no longer get in its way.
- Deleting an item from the Trash for good also removes the Trash's note about it, so the next item of that name isn't given a number.
- F2 in the Trash no longer renames an item there, which left it with nowhere to be put back to. The menus already left Rename out.
- Search results you delete, move or rename leave the list, instead of staying there until you search again.
- A search of subfolders stops when you leave it or start another. Before, one that had found nothing kept reading the rest of the folders in the background.
- Renaming a file or folder to the same name in other capitals ("photo.jpg" to "Photo.JPG") works on FAT and exFAT sticks and cards. Before, Rename and the name field in Properties said the name was already used, and only renaming several items at once got through.
- Renaming never replaces a broken link that already has the name.
- The arrow keys go on from the item you were on after the folder changes or is sorted another way. Before, they went on from whatever had taken its place in the list, so Shift with an arrow could select a neighbor you never chose.
- After you rename, paste or make an item, the arrow keys move from it instead of starting at the top.
- In Japanese and Chinese, the keys in a button's tooltip sit in full-width brackets, as they already did in Calendar, Cinema and Reader.
- A plugin's action can ask Files to open a folder or a document. A program, a script or anything else that would run is shown in its folder instead, chosen, for you to open.
- The plugin sandbox now keeps a plugin's program away from your terminals, your session's keyring, and devices such as the microphone.
- A plugin that prints without end, or stops reading what the app sends it, no longer makes the app use more and more memory.
- A plugin turned off in another app, Rivet Manager or rivetctl stays off when a plugin here saves something.
- In Aged Beige, what the pointer is on shows again: a tab's close button and the rows of pop-up lists and side panels were drawn in the window's own color under the pointer, so nothing stood out.
- In Aged Beige, the search field is sunk into the window like the style's other fields, where it was a flat box with a soft shadow.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- In Aged Beige, the close button of Preferences rises like the style's other flat buttons when pointed at and presses in while held, where it lit up as a red disc.
- Get Plugins shows each plugin's cover beside it. Covers are kept on your computer for a week, so they still show offline.
- In Preferences, Default view and Sidebar icons are each one control with the chosen option lit, as Light or dark is on the Appearance page, where each option was a word of its own.
- **From Rivetsoft.** The About page in Preferences now says who the app is from.
- **Rivetsoft's apps.** The color tip in Preferences now calls them by that name.

## 0.16.0

Get plugins right from Preferences, your tabs come back after a login, and an archive of more than 100,000 files asks before it moves in.

- With a screen reader, the zoom buttons in the status bar read as Zoom in and Zoom out, and the new tab button as New tab, instead of "plus" and "minus".
- With a screen reader, toolbar buttons that do something once (Back, Reload, Home) read as plain buttons, and the view or panel that is on reads as pressed.
- With high contrast on, backgrounds are plain black or white and the accent is darkened or lightened until it reads against them, in every style.
- Follows the text size on Rivet Shell's Accessibility page, on top of its own.
- **Window buttons that match.** With the app's own title bar, the bar now follows your title bar height, and its buttons look and sit like Softcore's.
- With a screen reader, the window is called by its title, right-click menus read as menus with menu items, and Shift+F10 puts the keyboard on the menu's first item.
- With a screen reader, the sidebar's and Peek's edges are called Sidebar width and Peek width and say their width as a whole percent.
- With a screen reader, Show places, Show the folder tree and the other on-or-off buttons read as toggles when off as well as on.
- Changing contrast, motion or text size in Shell Settings no longer flashes "Desktop colors changed".
- A pipe, socket or device is shown as what it is, whatever its name: one named like a picture or a video no longer stalls thumbnails or the preview.
- Stopping an Extract now ends unpacking a single compressed file (.gz, .xz, .bz2, .zst, .lz) too.
- A video, a sound file or a HEIC, AVIF or JPEG XL picture that keeps its helper program busy forever no longer holds up the preview: the helper is ended after 10 to 30 seconds.
- Extract Here stops an archive that unpacks to more than 10 GB or 100,000 files and removes what it had unpacked; Files asks before extracting it anyway.
- The Plugins page in Preferences has a Get Plugins tab: the plugins in the list for Rivet Files, each with what it may see and change, to install or update without leaving the app. What you install stays off until you turn it on.
- A Rivet Files window left open no longer wakes the processor 33 times a second to look for clipboard work.
- Scrolling a big folder takes about a sixth less processor time: icons are looked up, not searched for.
- **Tabs come back after a login.** When Softcore reopens your windows, Rivet Files opens the folders its tabs had, with the same tab in front.
- In Aged Beige and Retro, the buttons on Files' own title bar light up under the pointer, maximize and minimize included.

## 0.15.1

Emoji in your file names now show up in color. Name your folders accordingly.

- Esc in the Properties window's name field puts the name back. Press it again to close the window.
- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.
- In Glass, the location bar shows a focus ring while you type a path.
- In a narrow window, search no longer runs under the toolbar buttons: Search Subfolders becomes an icon.
- Emoji in file names show in color when a color emoji font, such as Noto Color Emoji, is installed.
- In the Retro style, a long page description in Preferences wraps onto a second line instead of running off the page's title.
- In Preferences, the System page's longer statuses, as in German, are shown whole, going under the setting's name when the row is too narrow.
- A long search hint in Preferences, such as the French one in Aged Beige, is no longer cut off.
- In Aged Beige dark, a selected file's icon sits in a small sunken well, so it stands out from the selection.

## 0.15.0

Plugins, PDF previews and six more languages. Also two new styles, one of them very beige.

- The Keyboard page says what Backspace does: it goes back, like Alt+Left. Alt+Up goes to the parent folder.
- **Your own keys.** Preferences' Keyboard page lists every action with its keys, and any of them can be changed: click a row and press the new keys. Reset puts one back, Reset All puts them all back, and the menus, Quick Actions and the toolbar's tips show the keys you chose.
- **Ctrl+N opens a new window and Ctrl+Shift+N makes a new folder**, as in other file managers. They were the other way around: Ctrl+N made a folder and Ctrl+Shift+N opened a window. The Keyboard page can swap them back.
- **F10 opens the menus on the panel** when Rivet Shell shows them there. It showed or hid the menu bar before; Ctrl+M still does.
- Ctrl+0 puts the zoom back to its usual size, Ctrl+PgDn and Ctrl+PgUp go to the next and previous tab beside Ctrl+Tab, Ctrl+Shift+PgDn and Ctrl+Shift+PgUp move the tab, and Alt+1 to Alt+9 go to that tab.
- Ctrl+? opens the Keyboard page too, beside F1, and the page now lists Ctrl+Y for Redo and Ctrl+4 for the column view.
- Keys with Ctrl no longer fire when Shift or Alt is held too, and letters follow your keyboard layout.
- The View menu says Menu Bar and Status Bar, as the other apps do.
- With no icon theme that has folder and file icons (only hicolor, as on a minimal system), Files shows its own icons instead of blank spaces.
- **Glass** is a third style beside Modern and Retro: the window shows the desktop behind it, blurred, and Clarity, Blur, Tint and Edge adjust it for every Rivet app. Where the desktop can't blur behind windows, Glass stays mostly solid.
- **Secondary text is easier to read.** Hints, subtitles and other quieter text now reach 4.5 to 1 contrast (WCAG AA) on every surface in Modern and Retro, in light and dark. In dark mode without a desktop color scheme, the main text is brighter too.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels such as "Alpha" and "Edge" are soft round tags with no outline.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder.
- Preferences and other windows inside Files stay on top of notices and the Zen mode hint, which used to draw over them.
- **Rivet's own icons are the default.** Folders, files and places use Rivet's set, in your colors. Your desktop's icon theme and any installed theme are still in Preferences, under Appearance, and a theme you picked before stays picked.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.
- On FreeBSD, Rivet Files lists mounted USB sticks, other drives and network shares in its sidebar.
- **Rivet Files speaks Spanish, German, French and Brazilian Portuguese.** It follows your system's language (`LANG`), with English for anything not translated yet. The first translations were drafted by machine and are waiting for native speakers to review them.
- **Dates, times, numbers and sizes are written your language's way.** In US English, dates and times now read the American way ("Mar 5, 2026", "2:05 PM").
- **Plugins.** Turn them on in Preferences, Plugins. A plugin can add actions to the right-click menu.
- The Checksums plugin comes with Files and stays off until you turn it on: Copy SHA-256 Checksum in the right-click menu, to check a download against the sum its site gives. It needs Python 3.
- **Rivet Files speaks Japanese and Simplified Chinese too.** The translations are machine-drafted, not yet reviewed by a native speaker.
- **Chinese, Japanese and Korean text draws in your system's CJK font** (Noto Sans CJK, for one), in the window and in file names, with Han characters in Japanese or Chinese shapes to match your language.
- **Plugins run in a sandbox.** A plugin's program sees its own folder and the files it's given, not the rest of your home. With bubblewrap installed, it also gets no network unless its row says Network. Without bubblewrap, the kernel's Landlock keeps it to its files, and on Linux 6.7 or later blocks its TCP connections too. Where neither works, a plugin waits until you let it run without a sandbox.
- **PDFs and comics (.cbz) show their first page** as thumbnails, in Peek and in Preview, with the page count. PDFs need PDFium on your system or an installed Rivet Reader; without it they keep the plain icon.
- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.
- **The Flatpak asks for less.** It no longer asks for the computer's system folders on top of your files.
- **Unmount works in the Flatpak.** It asks the system's disk service directly.
- **No dead ends in the Flatpak.** Menu items and settings that can't work in the sandbox, such as Open With, Open in Terminal and Connect to Server, are hidden.
- With its own title bar (decorations off), Files draws its window buttons like the other Rivet title bars: in your style, on the side and with the buttons chosen in Rivet Shell's Appearance.
- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- Enter in a dialog answers the dialog and nothing else. Before, it could also open the selected file: the one you had just moved to the Trash, say.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.
- Enter in the location bar opens the place you typed and nothing else. Before, it also opened whatever was selected in the folder you were leaving. The search box and the name field in Properties got the same fix.
- In Aged Beige, a selected file's name, the Open With button and other selected rows use the selection's own text color, so they stay readable.

## 0.14.1

A folder copied into itself no longer fills the disk trying. Plus safer renames and bookmarks, two crash fixes and a polish pass.

### Fixed

- Copying a folder into itself or one of its subfolders is refused, as moving one already was. It used to copy the folder into its own copy until the disk was full.
- Bulk rename never replaces another file. A new name that differs from an existing file's only in upper and lower case is flagged, and undoing or redoing a bulk rename stops when an old name is taken again. When only some items could be renamed, those can be undone.
- Adding, removing or renaming a bookmark changes only that bookmark in the bookmarks file shared with other file managers. It used to rewrite the file from the copy read at start, which dropped sftp:// and smb:// bookmarks and any added since.
- Closing the window while files are being copied or moved asks first, since closing stops them partway.
- Fixed two crashes: a Shift-click after the list got shorter (a file deleted, hidden files hidden), and turning off Show Hidden Files from the right-click menu on an empty spot.
- Choosing a lot of files at once in another app's Open window no longer hangs it.
- Pictures made in the same second no longer show each other's thumbnails.
- In the Retro style, the Preferences pages' headings show their names again instead of empty boxes.

### Changed

- The sidebar's places (Home, Documents, drives, the Trash) are symbols in the text color, so they're easy to read whichever icon theme the file list uses.
- The Peek button in the status bar no longer stays highlighted while Peek is open, so it looks like the buttons beside it.
- The right-click menus show the keys for Cut, Copy, Paste, Select All, Create New Folder, Move to Trash and Delete Permanently, as the menu bar does.
- The status bar says "2 items selected" when only files are selected; "other" is kept for when folders are selected too. Copying and moving show which item they're on ("3 of 7").
- The Modules page's descriptions wrap before their switches instead of running under them in a narrow window.
- Bulk Rename's list of methods fits "Uppercase / Lowercase", and its Rename button is the accent color like every other dialog's main button.
- A folder that can't be opened says so in the same place and size as an empty folder.

## 0.14.0

Moved the wrong folder? Undo is right there for ten seconds.

- **Undo on messages.** Moving, copying, renaming or trashing files says what it did with an Undo button beside it, in the status bar or floating over the window, for ten seconds.
- **Messages and dialogs** close with the same Close button and keys as the other apps.
- **Help > About Rivet Files** is named for the app; it said "About Rivet".
- **A build from source leaves the launcher and the file picker alone.** Run from a cargo `target` folder, with `RIVET_DEV=1` or for a screenshot, Rivet Files no longer adds its launcher entry or points the file picker at itself. `RIVET_DEV=0` lets a build do both.
- **AI Tools in Preferences.** A new page lists what AI assistants can do in Rivet Files. You can turn assistants off, turn single tools off, and choose whether a change waits for your OK (on by default). Moving something to the trash always asks.
- **The tools have the app's name in front.** For an AI program connected to `rivet-files mcp`, the tools are now `files_list`, `files_move`, `files_copy`, `files_trash` and `files_open_with` (they were `list`, `move`, `copy`, `trash` and `open_with`).
- **New toolbar and sidebar icons.** Back, Forward, Find, Open, Save, Preferences, Move to Trash, the folders and places and more now come from Rivet's own icon set: a thin line with a soft accent tone in Modern, and a stronger line in Retro, with a dot screen in larger areas and a hard accent shadow at small sizes.
- **A Modern icon.** Rivet Files has a cleaner Modern icon beside its Retro one. The window, About and the launcher show the one for your style and change when it does. The AppImage, Flatpak and AUR packages install the Modern one.
- **New description.** Rivet Files introduces itself as "The file manager your friends will want" in the app launcher, software centers and the AUR.

## 0.13.0

- **Rivet Files' command is now `rivet-files`.** On its first start it copies its settings, filters and actions from the old `rivet` folders, which stay where they were. Rivet Manager and rivetctl take the old `rivet` command away when they update Rivet Files, and the Open and Save windows it gives other apps keep working.
- **The Rivet look.** Rivet Files looks like the other Rivet apps: selected files have a tint and a thin accent edge instead of a solid fill, and the list's column headings, right-click menus, menu bar, search boxes, dialogs and buttons are the ones used across Rivet.
- **Preferences looks like Rivet Shell's Settings.** The sidebar runs the window's full height, each page has its title and a line on what it's for at its top, and a search field finds a page. Keyboard shortcuts (F1) are its Keyboard page.
- **Menus on the panel.** With Rivet Shell's App Menu item on a panel, Rivet Files' menus show there and the window leaves out its own menu bar. F10 opens them. Take the item off the panel, or use another desktop, and the menu bar comes back at once.
- A folder's right-click menu has Open in Rivet Edit, when Rivet Edit is installed.
- Return in a dialog moves files to the Trash, and never deletes permanently or empties the Trash. Those need a click.
- Messages along the bottom stay up for 6 seconds, and float over the window while the status bar is hidden.
- Files dragged in from other apps on Wayland are copied into the folder shown.
- The sidebar starts 220 points wide.

## 0.12.0

- Buttons in Preferences, the filter bar and the network view use Title Case (Make Default, Turn Off, Search Subfolders), message dialogs close with Close instead of OK, and hints and messages read as plain sentences. About now says what Rivet Files does, and the gray accent is spelled Gray.

- **Flexible spaces on the toolbar.** Add a Flexible Space in Preferences to push the buttons
  after it to the right; flexible spaces share the free width equally with the location bar.
- **The desktop's default apps**: Open uses the apps your desktop ships as defaults, such as
  GNOME's on Arch Linux. Before, a folder could open in Disk Usage Analyzer and a text file in a
  terminal editor.
- **Your terminal**: Open in Terminal opens the terminal chosen in Rivet Shell's Default Apps
  page, or the desktop's own choice elsewhere. Always Open With saves the choice without
  needing xdg-mime installed.
- **Modern or Retro**: Rivet Files follows the desktop's style, chosen in Rivet Shell's settings, and
  Preferences → Appearance → Style can keep it Modern or Retro on its own. Retro draws the file area,
  the location bar, the tab strip, buttons and menus with square 4 px corners, quiet ink outlines and
  hard shadows, as on Rivet's website, with full ink for what you choose, press or point at. The files
  sit on an outlined card. For full ink everywhere, set Retro to Loud on the Appearance page of Rivet
  Shell's settings.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop. A screen reader says each file as the
  arrows reach it, and reads the sidebar's places, the folder tree, Preferences and the filters.
  Each toolbar button is read by the name in its tooltip.
- **Zoom in Preview**: the wheel or a pinch zooms a picture, a double-click goes between fitting
  and 100%, and a zoomed picture can be dragged around.
- Preferences and the other windows inside Rivet Files stand out from the app behind them in every color scheme.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.
- **Tools for AI assistants.** `rivet mcp` lets an assistant list a folder, move, copy and rename files, move them to the trash, and open a file with an app, with no window open.

## 0.11.1

- **Thumbnails take less memory**: they're kept at the size they're shown, so a folder of 3,000
  photos keeps every thumbnail ready at the default zoom and scrolls back without loading them
  again. Rivet Files gives the memory back to the system when you leave the folder or it sits
  idle; after a long session in a folder of photos it holds about 120 MB instead of 180 MB.

## 0.11.0

- **Big folders sort faster**: sorting 100,000 files by name or type takes about a tenth of the time it did when they were made in no particular order, as in most real folders, so changing the sort or typing in the filter keeps up.
- **Smoother with many files selected**: right-clicking a large selection no longer slows the window down, and Peek reads an item's owner, group and dates once instead of on every frame, so it stays quick on network folders.
- An idle window follows desktop color changes right away.
- The Flatpak's app id is now `io.github.rivetsoft.rivet-files`. If you installed an earlier `rivet-files.flatpak`, install the new one and run `flatpak uninstall --delete-data io.github.ulinaaron.rivet-files`; your settings, bookmarks and Trash stay where they are.

## 0.10.0

- `./install.sh --uninstall` in the downloaded archive takes Rivet Files back off: the program in `~/.local/bin`, its app launcher entry and its icons.
- **A new icon**: the pink folder with the rivet through it, drawn in the website's colors with a plum outline and a hard shadow.
- **Open in Rivet Vice**: right-click an archive to look inside it before taking anything out. Shown when Rivet Vice, the archive manager, is installed.
- On Arch Linux under X11, the message about a missing keyboard library names the right package to install, `libxkbcommon-x11`, instead of `libxkbcommon`, which doesn't include it on Arch.
- The Empty Trash question is roomier and easier to read: the Trash's icon beside it, how many items are in it, and the buttons on the right, as in the Delete question.
- `rivet trash:///` opens straight on the Trash, as other file managers do, so a dock or launcher can open it there.
- **Settings changed in one window stay changed**: with several windows open, closing one no
  longer puts back the toolbar, view and other settings as they were when it opened. Each
  window saves only what was changed in it.
- **Return in a question presses the highlighted button**: Empty Trash, a message's OK and
  Replace in the file picker answer to Return, as Delete already did. Tab to Cancel and Return
  cancels; before, Return in the Delete and Open With questions went ahead even with Cancel
  focused.
- **Long names read better in the icon view**: they wrap between words and at hyphens instead
  of mid-word, a word is broken only when it is wider than the label on its own, and a name
  longer than two lines ends in an ellipsis. Select it to see the whole name, or hover for it.
- **Peek fits its panel**: a text preview wraps to the panel's width instead of running off its
  right edge, and the list view's columns narrow to make room for Peek, ending in an ellipsis
  (Type, Location and Size are left out when there is no room) rather than running past the
  edge of the window.
- The AUR packages also install libxkbcommon-x11, which Rivet Files needs to start under X11.

## 0.9.0

- **Crash reports leave out personal details**: your user and computer names, file paths and
  server addresses are taken out before the report is saved. Report on GitHub now opens an
  issue with the report already filled in, for you to check and send.
- A new icon in Rivet's pink, to match the rest of the apps and the website.
- **Smoother in big folders**: selecting files no longer slows the window down. In a folder of
  100,000 files, choosing one file used to make every frame 15 to 30 times slower, and selecting
  everything (or having Peek open) more than that; now it stays as quick as with nothing selected.
- **Column view keeps up**: the other columns are read in the background, so moving through
  large folders no longer pauses the window.
- **Opens sooner**: about 30 ms quicker to the first window (more with a large matugen setup).
- The column view's button shows the column view with any icon theme, not a theme's row of bars.

## 0.8.0

- Tabs look and work like Rivet Edit's and Rivet Terminal's (one shared strip): drag a tab to
  move it, with a glow, and when there are too many to fit they scroll, with
  < and > at the end. Files dropped on a tab still go to its folder.
- The current place and folder in the sidebar are marked the way the other apps mark a chosen
  item: a soft tile with an accent edge, the icon in its own colors.
- The disk usage bar under a drive is the theme's tertiary color (red when nearly full).
- **Column view** (Ctrl+4, View → Columns, or the toolbar): Miller columns. The folders above this
  one sit side by side (from Home, or from / outside it), and the column on the right shows what
  the chosen folder holds, or Peek for a chosen file when the Peek panel is closed. Click in
  any column to go there; ← and → (or Vim's h / l) move between columns.
- **Shortcuts**: Ctrl+N makes a new folder, Ctrl+Shift+N opens a new window (File → New Window).

## 0.7.0

### New
- **Thumbnails beyond pictures**: videos, PDFs, fonts, office files, e-books and anything else
  the system has a thumbnailer for (`/usr/share/thumbnailers`), and the shared
  `~/.cache/thumbnails` cache that other file managers use — Rivet reads it first and adds what it
  makes, following the freedesktop thumbnail rules (failures are remembered too).
- **Custom actions**: your own commands in the right-click menu. Each is a small `.action` file
  in `~/.local/share/rivet/actions`: a name, an icon, the command (`%F` the selected files, `%d`
  the folder…), when it shows (one item, several, empty space) and for which files (folders,
  types like `image/*`, endings like `.png`), with optional submenus, a terminal window, and
  once-per-item runs. Preferences → Modules counts them, opens the folder and can add an example
  to start from.
- **Split view** (F3, View → Split View, or Quick Actions): two folders side by side, each with
  its own history and a header naming its folder. Click a pane (or F6) to work in it — the
  toolbar, path bar, keyboard and Peek follow — drag files between them, or use Copy / Move to
  Other Pane from the right-click menu.
- **Copy and paste with other apps**: Copy or Cut in Rivet and paste in Dolphin, GNOME Files,
  Nemo or a terminal; copy files there and paste them into Rivet (a cut there moves them). Rivet
  offers files the standard ways (`text/uri-list`, `x-special/gnome-copied-files`, KDE's cut flag
  and plain paths), and only pastes its own copy while it's still the newest one. On X11 files go
  across as paths.
- **Drag files out to other apps** (Wayland): drag files out of the window into a browser upload,
  a chat, an editor or another file manager.

### Fixed
- A background job that fails (a copy, a thumbnail, a search) can no longer take the window down
  with it.
- Dragging the zoom slider no longer keeps a copy of every icon at every size in memory, and
  thumbnails beyond the last 800 shown are let go (they come back quickly from the disk cache).
- When a file changes, only its own thumbnail is redone (the old one stays until then), instead of
  every thumbnail in the folder.
- In split view, the other pane now updates when files change on disk too.
- Copy Location (and every other text copy: crash reports, the terminal link command) reaches
  other apps again, and pasting text into Rivet's fields from other apps works.
- Bold text uses the font's real bold face when the desktop font can't be read (it fell back to
  the regular one).

### Changed
- Rivet Files now lives in the [Rivet Apps](https://github.com/rivetsoft/apps) repository,
  beside Rivet FTP and Rivet Notes; its downloads, Flatpak id and AUR packages are unchanged.

## 0.6.0

### New
- **File picker**: Rivet can be the Open and Save window every app shows, through the desktop
  portal (xdg-desktop-portal). Open one or several files, pick a folder, save (the name is
  selected up to its extension), or save several files into a folder; filter by the app's file
  types; confirm before replacing. The window is a picker, not the file manager: the title and
  the app asking at the top, a short toolbar, the list view, and one strip at the bottom with the
  name, the file types, Cancel and Open / Save — nothing in it moves, deletes or changes files.
  Turn it on in Preferences → System → File picker or with `rivet --file-picker on`: Rivet goes in
  front of the pickers you had (kept as fallbacks) in `<desktop>-portals.conf`, and turning it off
  restores that line exactly (and only ever removes Rivet from a list it didn't set up). Not
  available inside Flatpak. (Its D-Bus support adds about 2.5 MB, 1 MB to the AppImage.)
- **Crash reports**: if Rivet stops because of a bug, it saves a plain-text report on this computer
  (`~/.local/state/rivet/crashes`) — version, what went wrong and where, the stack, and the system.
  Nothing is sent anywhere. The next start shows it once, with Copy Report, Open Folder and Report
  on GitHub (copies the report and opens a new issue to paste it into). Preferences → System lists
  the saved reports.

### Improved
- **Starts about 0.2 s faster** (back under 0.4 s for 100,000 files): checking whether ffmpeg is
  installed no longer holds up the window, and the monospace font loads in the background
  (terminal mode still gets it from the first frame). Preferences → Modules no longer pauses the
  window every few seconds while it looks for ffmpeg.
- **New Folder / New Document** redone: the folder (or file type) icon, where it goes, a raised
  name field outlined in the accent, and a live check under it — taken names and “/” are caught
  as you type (Create waits until the name works), and a leading dot is flagged as hidden. In
  the file picker, a new folder opens right away.
- The code passes Rust's linter (clippy) cleanly, and CI now fails on any new clippy warning.
- The Flatpak's bundled sources include the new D-Bus libraries, and the app metadata lists every
  release (`rivet-dev bump` now adds each new one).

## 0.5.0

### New
- **Zen mode** (F12, or View → Zen Mode): the files fill the window, with an empty border round
  them. Move the pointer into the border on the toolbar's, sidebar's or Peek's side and that panel
  slides in over the files; move away and it slides back out. Peek takes the other side if it
  shares one with the sidebar, and the menus live behind the toolbar's menu button.
- **Quick Open** (Ctrl+P, or View → Quick Open): a jump-anywhere bar. Type a few letters of any
  folder — recent ones, places, bookmarks, drives, folders here and under Home — and press Enter.
  Start with `/` or `~` to walk a path; Tab fills in the highlighted folder.
- **Quick Actions** (Ctrl+Shift+P, or View → Quick Actions): every menu command and view option in
  one searchable list — views, panels, sorting, layout, theme, going places, file commands. On /
  off options show their state and keep the list open, so you can flip several in a row; pick-one
  choices list only what you can switch to.
- **Terminal mode** (F7, Preferences → Appearance → Mode, View → Terminal Mode, or Quick Actions):
  a GUI that feels like a TUI. Everything is monospace, icons are Nerd Font glyphs colored by kind
  (drawn from any installed Nerd Font, your monospace font first), corners are square, shadows are
  gone and the sidebar, files and Peek sit in plain boxes with their titles in the border. Picture
  thumbnails give way to glyphs in the file list (Peek and Preview still show pictures). Without a
  Nerd Font the icons stay as they are.
- **Monospace Font** (Preferences → Appearance → Typography): used for text and code previews, and
  for everything in terminal mode. Type to find a font, like the interface font.
- **Vim keys** (an option, off unless you turn it on in Preferences → Behavior): `h` `j` `k` `l`
  move (in the list view `h` goes to the parent folder and `l` opens), `-` parent folder and `o`
  open in any view, `gg` `G` first / last item, counts (`5j`, `10G`), `V` visual mode (movement
  extends the selection; `y` / `d` act on it), `yy` copy, `dd` or `x` cut, `p` paste, `cw` rename,
  `D` move to Trash, `.` or `zh` hidden files, `H` `L` back / forward, `/` search, `:` Quick
  Actions and `~` Home. The status bar shows `-- VISUAL --` and any half-typed command. Typing
  letters no longer filters the folder while it's on (`/` does).

### Improved
- **Keyboard shortcuts** (F1) redone: keys drawn as key caps, cards in two columns, a search field
  ("rename", "ctrl d") and the missing shortcuts added. With Vim keys on they get their own card
  at the top.
- **View menu** tidied: the on / off items sit together, then Filters, Quick Open and Quick Actions.
- Sidebar drive usage is read every few seconds instead of on every redraw, so a slow or sleeping
  drive can't hold up the window.
- Preferences no longer looks fonts up again on every redraw (it did when fontconfig's tools were
  missing).

## 0.4.0

### New
- **Filters**: show a folder with only certain items — by type (folders, pictures, videos, audio,
  documents, archives, code & text, other), by name (contains / excludes / includes patterns like
  `*.jpg, IMG_*`) and by date modified. A filter is Global, for This folder, or for This folder &
  below; only one applies, and a folder's own filter comes first, then one set on a folder above
  it, then Global. A strip above the files says when one is on and how many items it hides. The
  Filters panel drops down over the files (strip funnel, a Filters toolbar button, View → Filters…
  or Ctrl+Shift+F), so the sidebar stays free for getting around. Saved in `~/.config/rivet/filters`.
- **Bulk Rename**: select several items and press F2 (or right-click → Bulk Rename…). Insert /
  overwrite text, date / time, numbering, remove characters, search & replace, upper / lower /
  title / sentence case — on the name, the extension or both, with a live preview that flags
  clashes before anything changes. One Ctrl+Z undoes the whole batch.
- **Convert & Resize** (uses ffmpeg): right-click → Convert To… for pictures (JPEG, PNG, WebP, GIF,
  BMP, TIFF), videos (MP4, WebM, MKV, GIF, MP3) and audio (MP3, Ogg, FLAC, WAV, M4A), one file or
  many, with a quality setting; keep the originals or replace them (originals go to the Trash).
  Right-click → Resize… for pictures: by percentage or to fit a box, as new copies or overwriting.
  Runs in the background.
- **Modules** page in Preferences: Bulk Rename and Convert & Resize each have an on/off switch.
  Convert & Resize switches itself off while ffmpeg isn't installed, and notices when it is.

### Improved
- README: features grouped, a Tools gallery (Filters, Bulk Rename).

### Fixed
- Arrows in the Bulk Rename and Resize previews are drawn, so they show with every font.

### Developer
- All developer scripts live in `utilities/` behind one command, `utilities/rivet-dev <command>`:
  `bump`, `release [--publish]`, `push`, `appimage`, `portable`, `install`, `link`, `screenshots`,
  `bench`… (`help` lists them). `push` and `release --publish` take in GitHub's commits first.

## 0.3.0

### New
- **Toolbar and status bar positions** (Preferences → Appearance → Window): the toolbar at the top
  or bottom, the status bar off, top or bottom. On the same edge they stack.
- **Preview**: a full-window light box for pictures, videos (muted playback), music covers and
  text. Right-click → Preview or press Space; ← / → (or the side arrows) step through the folder, Return opens the file,
  Esc, Space or a click outside closes it. Its bottom split button opens with the default app
  (named, with its icon) or picks another one.
- **Preferences** has a sidebar of pages: Appearance (with Window), Views, Behavior, Menu (with the
  toolbar), System and About. Appearance is split into roomy groups: desktop colors, style and accent,
  icons, typography, window. Help → About opens the About page.
- **Theme-tinted action colors**: info, danger, warning and success are 70% their usual hue and
  30% your theme accent. Delete Permanently, close-button hovers and errors use danger; Rename uses success.
- **Folder suggestions** while typing a path: a fuzzy-matched list of sub-folders under the
  location bar; Tab completes the highlighted one, Enter completes it and goes there, ↑/↓ pick.
- **Location bar**: drag across it to select the path as text; right-click it (or any folder in it)
  for Copy Location, Open in New Tab and Edit Location.

### Improved
- **Keyboard focus**: Tab now shows a clear accent ring on whatever has focus (menus, toolbar,
  sidebar, status bar, file list). The file list is a single Tab stop — arrows, Enter and Space
  work on the files from there — instead of every file being one.
- **Keyboard**: Ctrl+, opens Preferences with the keyboard; ↑/↓ move between its pages, Home/End
  jump, Esc closes, and the file view no longer reacts to those keys while Preferences has focus.
- **Light mode contrast**: file icons and thumbnails get a soft shadow on light backgrounds, Rivet's
  own page icons are tinted with a thin edge, and secondary text, panels and controls are stronger.
- **Properties** redesigned: big icon and name field, a Basic / Permissions switch, and roomy
  General, Dates, Ownership and Access cards.
- **F8** shows or hides the status bar.
- Esc in a Preferences text field or list only leaves it.
- README: minimal vs bloated screenshots.
- **Font picker**: type in the font list to narrow it to the closest matches; Enter picks the best one.
- Clearer System page (name · status · action rows) and no filler text in Preferences.
- Roomier Rename window.
- The status bar no longer repeats the free disk space (the sidebar's drive bars show it).
- Peek's split *Open with* button: full-height divider and an apps icon for choosing another app.
- README: Rivet's goals and a short roadmap.
- Code tidy-up: no compiler warnings, unused code removed.

### Fixed
- The `rivet` terminal command (Preferences → System → Link) could point at another AppImage app
  when Rivet was started from one; Rivet now only treats itself as an AppImage when it runs from it.

### Removed
- The niri-only code that moved check / screenshot windows to another workspace.

## 0.2.0

### New
- **Peek panel** (F11, View menu, status bar): a big preview of the selection with all its details.
  Pictures, videos that play right in the panel (muted, with seek), music covers, and text files
  with syntax highlighting in your theme's colors. Drag the grip to resize the preview.
  A split "Open with …" button (the arrow picks another app), plus Copy location, Rename, Trash and Properties.
- **Network** that works: finds servers on your network, lists SMB shares, connects (with a login
  window or as guest), disconnects, and *Connect to Server…* for smb://, sftp://, ftp://, dav:// addresses.
- **Compress and Extract Here**: zip, tar.gz, tar.xz, tar.zst and 7z, in the background, with undo.
- **Undo and redo** (Ctrl+Z / Ctrl+Shift+Z) for copies, moves, renames, Trash and new items.
- **Sidebar and Peek on either side** (Preferences → Window); the status bar buttons follow them.

### Improved
- Open With window redesigned; it always lists the current default app.
- Roomier right-click menus.
- Peek layout: small action buttons first, a full-width split *Open with …* button below (files only).
- Tidier menus with consistent shortcut labels; roomier hamburger menu; wider menu bar hover.
- Title bar setting reads *System* / *App*.
- Check and screenshot windows stay out of the way on niri.
- Release builds run on older glibc; Flatpak and AUR packaging.

### Removed
- Alt no longer peeks at a hidden menu bar (Ctrl+M shows it).

## 0.1.2

- bump.sh: one command to set the next version
- Delete dialog: roomier padding
- Clearer delete confirmation; the Delete key asks
- Highlighted sidebar rows recolor the same icon
- Appearance: grouped spacing, US spelling, drop auto-update hint
- Toolbar settings: trash-can button instead of 'Remove'
- Title bar setting: only in Preferences, clearer wording
- Toolbar settings: up / down chevron buttons instead of text
- Sidebar icon size: Off, Small, Medium, Large
- Highlighted rows show the icon as a solid recolored silhouette
- Active view / sidebar-mode buttons use the selected-file look; status bar padding
- Grid view: one tile style for hover and selection; names stay visible
- Faster big folders, zero idle CPU, 100k-file benchmark, mouse back/forward
- README: cleaner layout with concise emoji feature list
- Pop-up windows: close button only (no roll-up / maximize)
- Describe Rivet as a classic Linux file manager like Nemo, Thunar and Caja
- CI workflow and README badges
- README: logo above the title, not floated right
- Logo assets in the codebase
- Separate Keyboard Shortcuts and About; new purple folder + rivet icon
- Polish: one radius scale, even location pills, flat status bar, readable icons on highlights

## 0.1.1

- **AppImage**: Rivet now also ships as a single-file AppImage — download, `chmod +x`, run.
  "Add Rivet to the app launcher" from inside it points your menus at the AppImage.
- New app icon (window, launcher entry and AppImage).
- The archive's installer also installs the icon.

## 0.1.0 — first release

The first public version of Rivet Files: a Nemo-style file manager for Linux, written in Rust
with egui. No GTK or Qt.

### Browsing
- Icon, list and compact views; tabs; back / forward / up; breadcrumb location bar
  (click it to type a path) with Ctrl+L
- Sidebar with My Computer, Bookmarks (shared with other file managers), Devices with
  usage bars and eject, Network, and a folder-tree mode
- Filter-as-you-type and recursive search, picture thumbnails, hidden files toggle,
  sorting by name / size / type / date

### Files
- Copy, cut, paste, drag and drop, rename, new folder / document (from Templates)
- Trash following the desktop standard, with restore and empty
- Open with the default app, Open With…, Open in Terminal, Properties with permissions

### Looks
- Uses your system icon theme, or Rivet's own SVG icons recolored from your palette
  (primary / secondary / tertiary)
- Follows matugen, Noctalia and GTK colors live — no restart
- Surface elevations instead of borders, roomy toolbar and sidebar
- UI font and text size options
- Optional window decorations (system title bar or a built-in one)
- Customizable toolbar; hideable menu bar (Ctrl+M, Alt to peek, hamburger button)
- Preferences and Properties as movable, resizable windows inside the app

### System
- Desktop entry, "make default file manager", and a global `rivet` command
- `rivet --bench` for timings; ~0.2 s to first frame, ~1 ms per frame
