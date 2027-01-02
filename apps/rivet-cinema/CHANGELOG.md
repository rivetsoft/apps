# Changelog

## 0.4.0

- **Your comments stay put.** Rivet Cinema keeps the comments and blank lines you write in its settings file while it's closed. Saving used to throw them out.
- **Tools for AI assistants.** An AI app can see what is playing and what is in the queue, play files or add them to the queue, and pause, skip or seek. The new AI Tools page in Preferences has a switch for each tool, and a change asks you first. The command is `rivet-cinema mcp`.
- **One line for the AI tools in Rivetsoft's apps.** `rivet-cinema mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Preferences copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.

## 0.3.2

- The style choice in Preferences wraps onto a second row in a narrow window instead of being cut off.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- In Aged Beige, the close button of Preferences rises like the style's other flat buttons when pointed at and presses in while held, where it lit up as a red disc.
- **From Rivetsoft.** The About page in Preferences now says who the app is from.

## 0.3.1

Beige movie night, now with selections you can read.

- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.

## 0.3.0

A new beige house style for movie night, plus buttons that glow when you point.

- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.
- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.

## 0.2.0

Now showing in six more languages. No sound device, no drama.

- **Rivet Cinema speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese.** It follows your system's language (`LANG`), with English for anything not translated yet. The first translations were drafted by machine and are waiting for native speakers to review them. Tracks' languages, speeds and the subtitle delay are written your language's way too.
- The queue's heading keeps its buttons on a line of their own when its words leave no room.
- **A FreeBSD download (alpha).** Releases now carry an x86_64 archive for FreeBSD 15 beside the Linux downloads, with the same `install.sh`. Playback needs FreeBSD's `mpv` package.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.
- On a computer with no sound device (or none it can open), Rivet Cinema plays video without sound instead of stopping with "audio output initialization failed".
- When the keyboard focus moves to the video, its outline sits just inside it with a card's corners, instead of a huge rounded ring in Glass.

## 0.1.0

The first release, an alpha. Not there yet: streams and web addresses, a queue kept between
runs, an equalizer, and a menu of chapters.

- **Rivet Cinema, a new app**: plays video and music files, folders and `.m3u` or `.pls`
  playlists, in a queue you can drag to reorder, repeat and shuffle. Opening more files while it
  runs adds them to the queue, and files can be dropped on the window.
- **Plays what mpv plays**, through your system's libmpv: nearly every video and audio format,
  with hardware decoding where the graphics card has it. Install `mpv-libs` (Fedora), `libmpv2`
  (Debian, Ubuntu 24.04 and later), `libmpv1` (Ubuntu 22.04) or `mpv` (Arch). Without it the
  window still opens, says what to install and gives the reason, such as the mpv player being
  installed without libmpv.
- **The seek bar shows a frame** from wherever the pointer is, with the chapter's name.
- **Tracks and subtitles**: choose the audio language and the subtitles from menus, add a
  subtitle file, and move subtitles earlier or later. A subtitle file named like the video loads
  by itself.
- **Starts where you left off** in anything over a minute long. Press Home to start over.
- **Music** shows its cover, title, artist and album beside the queue, in a smaller window.
- **Full Screen** (F, F11 or a double-click) hides the controls and the pointer while it plays.
  **Keep on Top** puts the video in a small window of its own.
- **Media keys and the panel's player controls** work, each window on its own, and the screen
  stays awake while a video plays.
- **Keys like other players**: Space to pause, the arrow keys to seek and change the volume, [
  and ] for the speed. Preferences' Keyboard page lists every action, and any key can be changed
  there. Quick Actions (Ctrl+Shift+P) runs any action by its name, and F1 or Ctrl+? opens the
  Keyboard page.
- **Preferences** looks like Rivet Shell's Settings, with Appearance, Playback, Audio and
  subtitles, Keyboard and About pages.
- **Modern, Retro or Glass**, light or dark, in your desktop's colors and accent. Cinema follows
  the style chosen in Rivet Shell's settings, or keeps its own from Preferences.
- **A menu** in the controls' menu button, or on the panel's App Menu in Rivet Shell. Ctrl+M
  shows a menu bar.
- **The desktop's file picker** opens videos, music and subtitle files. With no file picker on
  the desktop, Cinema shows one of its own.
- **Screen readers and the keyboard**: Orca and other screen readers read the buttons, menus,
  check boxes and text fields, Tab shows a ring around the control that has the keyboard, and
  the playback controls stay on screen while it does. A focused queue row plays with Enter, goes
  with Delete and moves with Alt and the arrow keys. With higher contrast or less motion asked
  for in the desktop's settings, edges and quieter text get stronger and animations stop.
- **Right-click to copy and paste** in text fields.
- Crash reports are kept on this computer and shown once on the next start.
- On X11 without libxkbcommon-x11, it stops at start with the command that installs it.

