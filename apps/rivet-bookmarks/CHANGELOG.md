# Changelog

## Unreleased

- **When your Rivet Cloud server moves.** Rivet Cloud in Preferences has Change Address…: type the server's new
  address and this computer checks it's the same server, then uses it, staying paired and
  sending nothing again. Your bookmarks carry on syncing at the new address. When the server sends requests on to a new address, you're
  offered the switch instead of it being followed quietly, and a plain http address is flagged.
- **Full Preferences.** Preferences now has pages down a sidebar, as in the other Rivet apps:
  Appearance, Start page, Browsers, Rivet Cloud, Keyboard and About. On Appearance you can stop
  following the desktop's colors and choose light or dark, an accent and a text size. On Start
  page you can choose a picture to show behind the start page, or keep Rivet Shell's wallpaper.
- **Sync with Rivet Cloud.** Pair this computer with your own Rivet Cloud server in Preferences and
  turn on Sync bookmarks, and your bookmarks stay the same on every paired computer and in the
  server's phone app. Two computers can change different things about one bookmark and both
  changes stay; the same thing changed on both keeps the later change, and a removed bookmark
  stays removed. Pictures picked from this computer stay on it. The server also shows your
  bookmarks as a start page for any browser. Sync is off until you turn it on, and your bookmarks
  file doesn't change until then.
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
