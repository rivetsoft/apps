# Changelog

## 0.8.0

- **Your comments stay put.** Rivet FTP keeps the comments and blank lines you write in its settings file while it's closed. Saving used to throw them out.
- **Tools for AI assistants.** An AI app can list your saved connections and the folders on them, download from a server, upload to one, and open a connection for you. Downloads and uploads never write over a file. An upload always asks you first, and so does a download unless you turn that off. The new AI Tools page in Preferences has a switch for each tool. The command is `rivet-ftp mcp`.
- **One line for the AI tools in Rivetsoft's apps.** `rivet-ftp mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Preferences copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.

## 0.7.3

- The style choice in Preferences wraps onto a second row in a narrow window instead of being cut off.
- In Aged Beige, what the pointer is on shows again: a tab's close button and the rows of pop-up lists and side panels were drawn in the window's own color under the pointer, so nothing stood out.
- In Aged Beige, the search field is sunk into the window like the style's other fields, where it was a flat box with a soft shadow.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- In Aged Beige, the close button of Preferences rises like the style's other flat buttons when pointed at and presses in while held, where it lit up as a red disc.
- In Preferences, If it's already there, Double-click a file and Start in are each one control with the chosen option lit, as Light or dark is on the Appearance page, where each option was a word of its own.
- **From Rivetsoft.** The About page in Preferences now says who the app is from.

## 0.7.2

A file name with a line break in it now gets a polite no instead of a hang-up.

- SFTP: a file or folder with a line break in its name is refused with a line saying so. Before, it ended the connection.

## 0.7.1

A resumed transfer has stopped bragging about its speed.

- The speed shown for a resumed transfer counts only what was sent after it resumed, not the whole file.
- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.
- In the Retro style, a long page description in Preferences wraps onto a second line instead of running off the page's title.

## 0.7.0

FTP and FTPS join SFTP, for the servers still living in 1999.

- The Saved connections and Transfers buttons in the toolbar no longer stay highlighted while their panels are open, so they look like the other toolbar buttons.
- On X11 without libxkbcommon-x11, the app stops at start with the command that installs it, instead of crashing.
- **Your own keys.** Preferences' Keyboard page lists every action with its keys, and any of them can be changed: click a row and press the new keys. Reset puts one back, Reset All puts them all back, and the menus show the keys you chose.
- **Ctrl+N opens a new window and Ctrl+Shift+N makes a new folder**, as in other file managers. They were the other way around: Ctrl+N made a folder and Ctrl+Shift+N opened a window. The Keyboard page can swap them back.
- Ctrl+? opens the Keyboard page too, beside F1.
- Keys with Ctrl no longer fire when Shift is held too, and letters follow your keyboard layout.
- Preferences, Transfers has a speed limit in Kbit/s (off by default), so a big transfer can leave room for the rest of your connection.
- Preferences' headings in the Retro style show their letters again, where they showed boxes.
- Alt+Enter shows a file's properties beside Ctrl+I, as in the other Rivet apps.
- **Glass** is a third style beside Modern and Retro: the window shows the desktop behind it, blurred, and Clarity, Blur, Tint and Edge adjust it for every Rivet app. Where the desktop can't blur behind windows, Glass stays mostly solid.
- **Secondary text is easier to read.** Hints, subtitles and other quieter text now reach 4.5 to 1 contrast (WCAG AA) on every surface in Modern and Retro, in light and dark. In dark mode without a desktop color scheme, the main text is brighter too.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels such as "Alpha" and "Edge" are soft round tags with no outline.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder.
- Both panes show files and folders in Rivet's own icons, colored to match the rest of the window, instead of the desktop's icon theme.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.
- **Rivet FTP speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese**: the window, the `rivet-ftp` commands and the panel plugin. It follows your system's language (`LANG`), with English for anything not translated yet. The first translations were drafted by machine and are waiting for native speakers to review them.
- **Sizes, times and dates are written your language's way**, in the lists, Properties and the transfers.
- On the SSH Keys page, a key's buttons sit under its details, so they no longer cover its name and fingerprint.
- Connect to FTP and FTPS servers, with the same two panes, queue and saved connections as SFTP. FTPS can be explicit or implicit, and FTP and FTPS can use passive or active mode.
- Retrying an FTP or FTPS file transfer that stopped partway picks up where it left off.
- FTPS asks before trusting a certificate that no authority vouches for, and warns if it changes.
- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.
- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- Clear Finished clears the finished transfers instead of crashing Rivet FTP.
- After you disconnect and reconnect, each transfer's progress and result show on its own row, not on a row from the last connection.
- Disconnecting stops an SFTP transfer that's under way, instead of letting it run on behind a row that says Disconnected, and Retry carries on from where it stopped.
- Retry stays off while you're connected to a different server, so a failed transfer never goes to the wrong one.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.

## 0.6.0

Drop files on the window and up they go.

- **Menus on the panel.** With Rivet Shell's App Menu item on a panel, Rivet FTP's menus show there and the window leaves out its own menu bar and menu button. F10 opens them there. Take the item off the panel, or use another desktop, and the menu bar comes back at once.
- **Preferences looks like Rivet Shell's Settings.** The sidebar runs the window's full height, and each page has its title and a line on what it's for at its top.
- Return no longer deletes from the server or replaces files there: in "Delete from the server?" and "Replace?", Return now closes the dialog without doing anything. Deleting or replacing takes a click on its button.
- Saving settings keeps lines this version doesn't know, so going back to an older version no longer drops settings a newer one wrote.
- **Tabs drag to reorder.** The connection tabs are the shared tab strip, so they move by dragging like Files' and Terminal's.
- **Filter a folder.** Each pane has a filter field above its list.
- **Drop files on the window to upload them** to the server folder that's open.
- Keyboard shortcuts are a Keyboard page in Preferences instead of a window of their own.
- Messages show in a status bar along the bottom of the window, with Dismiss.
- Lists, the sidebar, menus, dialogs, progress bars and spinners are the ones every Rivet app shares, so the selected row is tinted with an accent border instead of filled.
- Asking for a new folder, a rename, a delete or a category uses the shared dialogs; Return never confirms a delete.
- Toolbar buttons with no icon in your icon theme show Rivet's own icons, or a word, instead of symbols.
- After a crash, Rivet FTP shows what went wrong the next time it opens, with a way to report it on GitHub.
- **A Modern icon.** The app has a cleaner Modern icon beside its Retro one. The window, About and the launcher show the one for your style and change when it does.

## 0.5.0

- The connection menu's Copy SSH Command is spelled like the other menu items.
- Retry on a failed transfer stays one word, instead of wrapping to "Retr / y".

- **Modern or Retro**: Rivet FTP follows the desktop's style, chosen in Rivet Shell's settings, and
  Preferences → Appearance → Style can keep it Modern or Retro on its own. Retro draws the panes,
  the transfer list, the saved connections, tabs, text fields, menus and dialogs with square 4 px
  corners, quiet ink outlines and hard shadows, as on Rivet's website, with full ink for what you
  choose, press or point at. Preferences headings sit on tags. For full ink everywhere, set Retro to
  Loud on the Appearance page of Rivet Shell's settings.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.
  Each file list is one Tab stop that the arrow keys move through, and a screen reader reads
  each file as you reach it.
- **Zoom in Preview**: the wheel or a pinch zooms a picture, a double-click goes between fitting
  and 100%, and a zoomed picture can be dragged around.
- Preferences and the other windows inside Rivet FTP stand out from the app behind them in every color scheme.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.

## 0.4.2

- An idle window follows desktop color changes right away.

## 0.4.1

- **A new icon**: two panes with files going each way between them, in place of the folder, drawn in the website's colors with a plum outline and a hard shadow.
- **Return in a question presses the highlighted button**: Delete, Replace, the changed-on-the-
  server question and Info answer to Return. Tab moves between the buttons, and Return on
  Cancel cancels.
- Tab moves through the New Key window, where it used to switch panes behind it.

## 0.4.0

- A new icon in Rivet's pink, to match the rest of the apps and the website.
- **Smoother with big folders and long transfer lists**: scrolling and redrawing no longer
  slow down as a folder or the transfer list grows (thousands of files draw as quickly as a few).
- **This computer's folders open without a pause**: they are read in the background, about three
  times faster, and the window stays responsive while a slow drive answers.
- **Opens sooner**: the first frame is ready about 100 ms earlier.
- Going up a folder scrolls to the folder you came from, even in a long list.
- **A cleaner transfer list**: it sits in a card under the panes, with a line that fills as the
  batch goes. Transfers still to go are listed first. Each one shows its file's icon and a mark
  for done or failed. Retry Failed sends every failed one again, and right-clicking a finished
  transfer removes it from the list.

## 0.3.0

- Rivet Shell's FTP plugin: your saved connections on the panel and in the launcher (`@ftp`),
  each opening a new window connected to it (turn it on in the shell's Settings, Plugins).
- Ctrl+N makes a new folder and Ctrl+Shift+N opens a new window (File → New Window); a new
  connection is Ctrl+Shift+K. Ctrl+Shift+Tab goes to the previous tab again (Ctrl+Tab used to
  catch it).

## 0.2.0

- Code in the preview takes Rivet's own code colors (a color for keywords, strings, numbers,
  functions and types), leaning toward your desktop's colors and accent, the same as Rivet Edit
  and Rivet Terminal: distinct, familiar colors that still sit in your theme.

## 0.1.0

The first version. SFTP only; FTP and FTPS come later.

- Two panes (this computer and the server) with Rivet's path bar, sortable columns and previews.
- Saved connections in groups, tabs for several at once, and a quick-connect bar.
- Transfers by drag and drop, double-click or Upload / Download, with a queue; files already
  on the other side are compared (dates and sizes) before anything is replaced.
- Edit server files in any app; each save is sent back, with a check for changes made meanwhile.
- Info and permissions (chmod), rename, new folder and delete on the server.
- SSH keys: list, make, copy and add to servers; a key per connection; passwords and
  passphrases in the desktop keyring when asked to.
- A command line for saved connections (`list`, `add`, `ssh`, `sftp`, `url`, `keys`), and an
  ssh_config so plain `ssh`, `scp`, `rsync` and `git` reach them by name.
- Preferences for the look, the menu bar and toolbar, transfers and connections.
- `--install-desktop-entry` adds Rivet FTP to the app launcher.
