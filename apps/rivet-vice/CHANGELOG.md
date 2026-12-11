# Changelog

## 0.3.0

Rivet Vice dresses like the rest of the family now: your accent, your style, light or dark.

- Show in Files opens the folder in the file manager chosen for folders, else Rivet Files, where away from GNOME and KDE it could open in another app that lists folders.
- Rivet Vice follows your accent color, style and light or dark choice, set in its new Preferences, which also has a Keyboard page and About.
- The menus are in the toolbar's menu button, or on the panel's App Menu in Rivet Shell; the menu bar can be turned on with Ctrl+M.
- Selected rows use the tint and thin accent edge used across Rivet, and the headings, find box, empty window and New Archive dialog match the other apps.
- Messages along the bottom go after 6 seconds; a problem stays, with the archive tool's own words after it.
- Files can be dropped on the window on Wayland too.
- Crash reports are kept on this computer and shown once on the next start.
- **A Modern icon.** The app has a cleaner Modern icon beside its Retro one. The window, About and the launcher show the one for your style and change when it does.

## 0.2.0

- **The file picker works**: Open Archive shows archives in the desktop's own file picker, which
  didn't open before. With no file picker on the desktop, Vice shows one of its own.
- **Modern or Retro**: Rivet Vice follows the desktop's style, chosen in Rivet Shell's settings.
  Retro draws the list's rows and headings, the box shown while dropping files, the quick panel and
  menus with square 4 px corners, quiet ink outlines and hard shadows, as on Rivet's website, with
  full ink for what you choose, press or point at. For full ink everywhere, set Retro to Loud on the
  Appearance page of Rivet Shell's settings.
- **Looks like Rivet Files**: the toolbar has Rivet Files' icon buttons, each with a tooltip,
  and its location bar with a button for each folder. The list shows each file's type icon and
  a Type column, and selected rows look the way they do in Rivet Files. With no archive open,
  the window says to open one or drop one, with buttons for both.
- **Add to an archive**: Add puts files into the folder shown in a zip, 7z or tar archive, and
  files dropped on such an archive go in too. A name already in the archive gets a number after
  it, so nothing is written over.
- **Find and sort**: Ctrl+F finds names anywhere in the archive, and the sort button sorts by
  name, size, type or date, either way round. Ctrl+N makes a new archive of files, Ctrl+E
  extracts everything, and a row's right-click menu extracts it.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop. In the file list, the arrow keys select the row they reach and Enter opens a folder.
- New Archive and the other windows inside Rivet Vice stand out from the app behind them in every color scheme.
- **Copy and paste work in Rivet Vice's text fields.** Before, Ctrl+C and Ctrl+V did nothing there.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.

## 0.1.1

- An idle window follows desktop color changes right away.

## 0.1.0

- **Rivet Vice, a new app**: open an archive and see what is in it, folder by folder, with
  each thing's size and when it was last changed. Zip, tar of every kind, 7z and more, using
  the archive tools the computer already has.
- **Extract All** takes everything out into a folder you choose. Select some rows and
  **Extract Selected** takes out only those. Nothing already there is written over.
- **Make an archive**: Compress a Folder, or drop files on the window, then choose its name
  and kind (zip, tar.gz, tar.xz, tar.zst or 7z).
- **With no window**: `rivet-vice --extract-here`, `--extract-to FOLDER` and `--compress` do
  the same from a terminal or another program.
