# Changelog

## 0.5.0

Pictures in the terminal: `kitten icat` finally shows you the cat.

- **Pictures in the terminal.** Programs that show pictures with kitty's graphics protocol now draw real images: `kitten icat`, chafa and timg in kitty mode, yazi's previews, and apps built on ratatui-image, such as music players showing album art. Pictures scroll with the text and the scrollback, leave with it when the screen is cleared, and are kept under about 190 MB per pane, letting go of the oldest first. Sixel and iTerm2 pictures aren't supported yet.
- **Menus on the panel.** With Rivet Shell's App Menu item on a panel, Rivet Terminal's menus show there and the window leaves out its own menu bar and menu button. Take the item off the panel, or use another desktop, and the menu bar comes back at once.
- **Preferences looks like Rivet Shell's Settings.** The sidebar runs the window's full height, and each page has its title and a line on what it's for at its top.
- Saving settings keeps lines this version doesn't know, so going back to an older version no longer drops settings a newer one wrote.
- **The menu bar is off by default.** The menus are in the menu button on the tab bar. Show Menu Bar (Ctrl+Shift+M) brings the bar back.
- Find, the tab and pane menus, the questions before closing and the notes along the bottom now look and behave as they do in the other Rivet apps. Return never closes a tab with something running; it keeps it.
- Dropping files on a pane types their paths into it, quoted for the shell, under a highlight that says so.
- One Pane at a Time is now called Zoom Pane.
- After Rivet Terminal stops because of a bug, it offers to report it the next time it starts.
- The toolbar's buttons and Preferences' Appearance, Keyboard and About pages are the shared ones, with the same sizes, icons and wording as the other apps.
- **The layout buttons** use Rivet's own symbols for each pane layout.
- **A Modern icon.** The app has a cleaner Modern icon beside its Retro one. The window, About and the launcher show the one for your style and change when it does.
- **Rivet Cloud is now Burrow Bubble.** Its page in Preferences has the new name. This computer's pairing carries over the first time the app reaches the server, so there's nothing to pair again.

## 0.4.0

- Rivet Cloud, the server you host yourself, is early and not released yet: the features below that use it need a server built from source or its edge image.
- **Rivet Cloud**: pair this computer with your own Rivet Cloud server on the Rivet Cloud page of
  Preferences and turn on Sync settings, and the look, font, color scheme and cursor follow you to
  every paired computer. The shell to run and window sizes stay on each computer. A cloud icon in
  the tab bar shows how the last sync went, with Sync Now. If the server moves, Change Address…
  keeps the pairing, and Forget This Server… works even when the old server is gone.
- **Move a pane from the keyboard**: Ctrl+Alt+Shift+. and Ctrl+Alt+Shift+, swap the pane with the
  one after or before it, as dragging it by its grip does. Both are in the command list too.
- **Closing out of sight**: a window that's covered or on another workspace closes as soon as
  its program ends, and gives its memory back then, instead of waiting until it's shown again.
- **Modern or Retro**: Rivet Terminal follows the desktop's style, chosen in Rivet Shell's settings,
  and Preferences → Appearance → Style can keep it Modern or Retro on its own. Retro draws panes, the
  find bar, the quick panel, menus and Preferences with square 4 px corners, quiet ink outlines and
  hard shadows, as on Rivet's website, with full ink for what you choose, press or point at. The
  focused pane is outlined in the accent instead of dimming the others, and section names in
  Preferences sit on tags. For full ink everywhere, set Retro to Loud on the Appearance page of
  Rivet Shell's settings.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.
- Preferences and the other windows inside Rivet Terminal stand out from the app behind them in every color scheme.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.
- **Your desktop's colors on the web.** While this computer is paired with Rivet Cloud, Rivet Terminal sends the desktop's colors to your server when they change, so the web app and your phone can follow them (Preferences, Look, "Follow NAME's Desktop"). Only the colors are sent, and nothing is sent from a computer that isn't paired.

## 0.3.3

- Memory freed by a closed window or pane goes back to the system once all of them have closed,
  and again whenever Rivet Terminal sits idle with memory to spare.

## 0.3.2

- Closing a tab or pane with a long scrollback now gives its memory back to the system, so
  Rivet Terminal shrinks again instead of staying at its largest size.
- Scrollback keeps at most 100,000 lines, the most Preferences offers. A settings file that
  asks for more gets 100,000, which keeps one pane under about half a gigabyte.
- **Block pictures without gaps**: block characters such as ▀ and █ fill their whole cell, so
  pictures drawn with them, like rivetfetch's mascot, show without stripes between the lines.
- An idle window follows desktop color changes right away.

## 0.3.1

- **A new icon**: a green window with a prompt and a yellow cursor, drawn in the website's colors with a plum outline and a hard shadow.
- When Rivet Terminal asks before closing something that is still running, Return closes it
  and Escape cancels.
- In that question, Tab to Cancel and Return now cancels. It used to close anyway.

## 0.3.0

- A Rivet color theme, in Rivet's own pink, blue and yellow.
- A new icon in Rivet's pink, to match the rest of the apps and the website.
- **Move panes and tabs between windows.** Drag a pane by the bar at its top onto another
  pane to swap them, or out of the window: it moves to the Rivet Terminal window you let go
  over, or opens in a window of its own. Tabs pulled down out of the strip move the same way.
  Detach Pane and Move Pane To are in the File menu and a pane's right-click menu, and a tab's
  right-click menu has Detach Tab and Move Tab To. What runs in them keeps running.
- Every Rivet Terminal window is now part of one running program, so they can trade panes and
  tabs. Opening Rivet Terminal again adds a window to it; `--separate` opens one that stays apart.
- File has Close Window, and Quit closes every window.

## 0.2.0

- Drag a tab to move it: it lifts and follows the pointer with a glow, the
  tabs it passes slide aside, and it glides into place when let go. Ctrl+Shift+, and
  Ctrl+Shift+. still move the open one.
- **Faster drawing**: a full screen draws in about a third of the time, a whole row of text at
  a time, with runs of one background as one rectangle. The screen is copied out quickly and
  drawn after, so a program's output keeps streaming in while a frame is drawn (`cat` of a big
  file finishes sooner).
- Columns line up with the font's real advance, so long lines of text stay on the grid.
- The scrollback marker and the bell flash show while a program hides the cursor.

## 0.1.0

The first version.

- Tabs, each with one or more panes in a layout: Tall, Fat, Grid, Side by Side, Stacked, or one
  at a time; new tabs and panes start in the current folder.
- The terminal (`crates/rivet-term`, on alacritty_terminal): 24-bit and 256 colors, bold,
  italic, underlines, strikethrough, wide characters, the alternate screen, mouse reporting,
  bracketed paste, focus reports, program titles, OSC 52 copying, the bell.
- Colors from the desktop and accent, the same as Rivet Edit's code colors (Rivet's default palette
  leaning toward the theme), or any of the shared
  color themes, previewed in the quick panel.
- Selecting (drag, double-click a word, triple-click a line, Alt for a block), copy and paste,
  Ctrl+click links, scrollback with search, clear scrollback.
- Ctrl+Shift keys like kitty's, a command list (Ctrl+Shift+P), a right-click menu, an optional
  menu bar, and Preferences like the other Rivet apps: font, size, cursor, padding, shell,
  scrollback, copy on select, the bell, asking before closing a running program.
