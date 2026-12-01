# Changelog

## Unreleased

- In the Retro style, outlines are a stronger version of the text color, tinted by your colors, instead of gray: bright in dark mode and deep in light mode.
- **First version.** Bookmarks in groups, with names, notes, tags and icons, kept in a plain file.
  Drag to arrange them, search as you type, and press Ctrl+P to open any of them. Links open in
  your default browser.
- **A start page for your browser.** A page on this computer with a search box over your links,
  in your desktop's colors and style and over your wallpaper, changing when they do. Preferences
  runs it whenever you're logged in and makes it the home page of Firefox and its forks, and of
  Chromium and the browsers made from it, putting back what they had when you turn it off.
- **A toolbar like the other apps'.** The search box is raised, with a magnifier, a clear button
  and Esc to clear, and Add Link and Add Group are icon buttons beside it.
- **The start page keeps running after an install or update.** It always runs the installed
  program, and installing or updating starts it again. Preferences says when it can't run and
  why, with a Restart button, and `rivet-bookmarks service status`, `start`, `stop` and
  `restart` do the same from a terminal.
- **Import a browser's exported bookmarks**, and export yours as a file any browser imports.
- **On Rivet Shell's panel**, with the Bookmarks plugin: your groups in its menu and every link in
  the launcher under `@bookmarks`.
