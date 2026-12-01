# Changelog

## Unreleased

- In the Retro style, outlines are a stronger version of the text color, tinted by your colors, instead of gray: bright in dark mode and deep in light mode.
- In the Retro style, the quick panel, in-app windows and menus have square 4 px corners and ink outlines, like the rest of the desktop.
- In the Retro style, the list's rows and headings have square 4 px corners, chosen rows are
  outlined in ink, and the box shown while dropping files is outlined in ink with a hard shadow,
  like the rest of the desktop.
- **The file picker works**: Open Archive shows archives in the desktop's own file picker, which
  didn't open before. With no file picker on the desktop, Vice shows one of its own.
- **Modern or Retro**: Vice follows the desktop's style, chosen in Rivet Shell's settings. Retro draws windows, menus and controls with ink outlines and hard shadows, as on Rivet's
  website, with 4 px corners on buttons and selected items in solid colors outlined in ink.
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
