# Changelog

## 0.8.0

- **Your comments stay put.** Rivet Terminal keeps the comments and blank lines you write in its settings file when it saves. Saving used to throw them out.
- **Tools for AI assistants.** An AI app can list the terminals you have open, read what one shows, and run a command in a new tab where you can watch it. Reading a terminal asks you first unless you turn that off, since it can show passwords and keys. Running a command always asks you first. The new AI Tools page in Preferences has a switch for each tool. The command is `rivet-terminal mcp`.
- **One line for the AI tools in Rivetsoft's apps.** `rivet-terminal mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Preferences copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.
- **No false crash window.** Rivet Terminal no longer says it closed unexpectedly when its `--help` or `--version` output isn't read, as in `rivet-terminal --help | true`.

## 0.7.0

- Typing Chinese, Japanese and Korean through an input method (fcitx5, IBus): what is being composed shows at the cursor, underlined, and the list of candidates opens beside it.
- A window with the keyboard in a text field no longer redraws itself many times a second while an input method (fcitx5, IBus) runs.
- The style choice in Preferences wraps onto a second row in a narrow window instead of being cut off.
- In Aged Beige, what the pointer is on shows again: a tab's close button and the rows of pop-up lists and side panels were drawn in the window's own color under the pointer, so nothing stood out.
- In Aged Beige, the search field is sunk into the window like the style's other fields, where it was a flat box with a soft shadow.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- In Aged Beige, the close button of Preferences rises like the style's other flat buttons when pointed at and presses in while held, where it lit up as a red disc.
- In Preferences, Cursor is one control with the chosen option lit, as Light or dark is on the Appearance page, where each option was a word of its own.
- **From Rivetsoft.** The About page in Preferences now says who the app is from.
- **Rivetsoft's apps.** The About line now says the look of Rivetsoft's apps.

## 0.6.1

Emoji in color, right in the terminal. Your build log has never looked so festive.

- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.
- Emoji show in color when a color emoji font, such as Noto Color Emoji, is installed, and keep to their two cells. Flags, skin tones and family emoji that take more cells are drawn as one emoji across them.
- In the Retro style, a long page description in Preferences wraps onto a second line instead of running off the page's title.

## 0.6.0

Y or N, in six more languages. Other apps can open it now, and it finally knows where you were.

- Rivet Terminal opens in the folder it was started from, even when it's already running, so Rivet Files' Open Terminal Here and custom actions that run in a terminal land in the right folder instead of your home folder.
- The cloud icon is gone from the tab bar. Settings sync works as before, and how it's going is on the Burrow Bubble page of Preferences. When a sync fails, a note says so, with a button that opens that page.
- Ctrl+Shift shortcuts in Rivet Terminal now follow the letter you typed, so on AZERTY and QWERTZ keyboards they run the command on the key instead of the one that sits in that place on a US keyboard. Layouts without Latin letters keep working by key position.
- On X11 without libxkbcommon-x11, the app stops at start with the command that installs it, instead of crashing.
- **Your own keys.** Preferences' Keyboard page lists every action with its keys, and any of them can be changed: click a row and press the new keys. Reset puts one back, Reset All puts them all back, and the menus and All Commands show the keys you chose. A key with Ctrl and a letter needs Shift too, so it never takes a key the program in the terminal uses.
- **Ctrl+Shift+Q closes the window**, as in GNOME Terminal and Konsole. It closed the tab before; Ctrl+Shift+W closes the pane, and the tab with its last pane.
- **Ctrl+Shift+PgUp and Ctrl+Shift+PgDn move the tab**, as Ctrl+Shift+Comma and Ctrl+Shift+Period do. They scrolled a page before; Shift+PgUp and Shift+PgDn still do.
- Ctrl+PgUp and Ctrl+PgDn go to the previous and next tab, and Ctrl+Shift+? opens the Keyboard page.
- **Glass** is a third style beside Modern and Retro: the window shows the desktop behind it, blurred, and Clarity, Blur, Tint and Edge adjust it for every Rivet app. Where the desktop can't blur behind windows, Glass stays mostly solid.
- **Works with xdg-terminal-exec.** Apps that open a terminal through it now run their command in Rivet Terminal, in the right folder.
- **Secondary text is easier to read.** Hints, subtitles and other quieter text now reach 4.5 to 1 contrast (WCAG AA) on every surface in Modern and Retro, in light and dark. In dark mode without a desktop color scheme, the main text is brighter too.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels such as "Alpha" and "Edge" are soft round tags with no outline.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder.
- Preferences stays on top of notices, the find bar and the drop highlight, which used to draw over it.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.
- On FreeBSD, a tab is named for the program running in it, a new tab or pane opens in the folder you were in, and closing one that's busy asks first, as on Linux.
- **Tab completes without a frame.** Pressing Tab or Shift+Tab in the terminal no longer draws a big rounded outline across the text. The keys still go to your shell, so completion works as before.
- **Rivet Terminal speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese.** It follows your system's language (`LANG`), with English for anything not translated yet. The first translations were drafted by machine and are waiting for native speakers to review them.
- **Shortcuts on your layout.** Ctrl+Shift with a symbol key now does what the symbol on the key says: Ctrl+Shift with the German layout's + key makes text bigger, the Russian layout's . key moves the tab right, and Dvorak's , key moves it left instead of closing the pane.
- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.
- **Y or N.** When closing something would stop a running program, Y now closes it and N keeps it, as well as Tab, Enter and Esc as before.
- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- **Japanese and Chinese systems get a monospace font again.** Terminal text lines up on its grid, where it could draw in a proportional CJK font before.
- Esc closes Preferences even when the terminal had the keyboard.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.

## 0.5.0

Pictures in the terminal: `kitten icat` finally shows you the cat.

- **Pictures in the terminal.** Programs that show pictures with kitty's graphics protocol now draw real images: `kitten icat`, chafa and timg in kitty mode, yazi's previews, and apps built on ratatui-image, such as music players showing album art. Pictures scroll with the text and the scrollback, leave with it when the screen is cleared, and are kept under about 200 MB per pane, letting go of the oldest first. Sixel and iTerm2 pictures aren't supported yet.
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
