# Changelog

## 0.10.0

- **One line for the AI tools in Rivetsoft's apps.** `rivet-edit mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Preferences copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.
- **Your comments stay put.** Rivet Edit keeps the comments and blank lines you write in its settings file when it saves. Saving used to throw them out.
- **No false crash window.** Rivet Edit no longer says it closed unexpectedly when its `--help` or `--version` output isn't read, as in `rivet-edit --help | true`.

## 0.9.0

- A window with the keyboard in a text field no longer redraws itself many times a second while an input method (fcitx5, IBus) runs.
- A new file takes the keyboard straight away, so you can start typing without clicking in it first.
- The style choice in Preferences wraps onto a second row in a narrow window instead of being cut off.
- A plugin's command opens files in the open folder or beside the open file, and nowhere else.
- The plugin sandbox now keeps a plugin's program away from your terminals, your session's keyring, and devices such as the microphone.
- A plugin that prints without end, or stops reading what the app sends it, no longer makes the app use more and more memory.
- A plugin turned off in another app, Rivet Manager or rivetctl stays off when a plugin here saves something.
- In Aged Beige, what the pointer is on shows again: a tab's close button and the rows of pop-up lists and side panels were drawn in the window's own color under the pointer, so nothing stood out.
- In Aged Beige, the search field is sunk into the window like the style's other fields, where it was a flat box with a soft shadow.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- In Aged Beige, the close button of Preferences rises like the style's other flat buttons when pointed at and presses in while held, where it lit up as a red disc.
- In Japanese, the keys in a button's tooltip sit in full-width brackets, as they do in the other apps.
- In the Git panel, Commit is drawn like every other app's main button in each style.
- Get Plugins shows each plugin's cover beside it. Covers are kept on your computer for a week, so they still show offline.
- In Preferences, the icon theme, the file icons, Indent with and the tab size are each one control with the chosen option lit, as Light or dark is on the Appearance page, where each option was a word of its own.
- **From Rivetsoft.** The About page in Preferences now says who the app is from.

## 0.8.0

Get plugins right from Preferences, and your files come back after a login. Plugin formatters now stay in the sandbox, where they belong.

- A plugin's formatter now runs in the plugin sandbox: it reads the file's folder and your own tools, and can't reach the rest of your home or the network.
- A plugin's program can no longer reach the session bus, Wayland or other programs' sockets from inside the sandbox.
- The Plugins page in Preferences has a Get Plugins tab: the plugins in the list for Rivet Edit, each with what it may see and change, to install or update without leaving the app. What you install stays off until you turn it on.
- Typing and scrolling in a big file take less than half the processor time they did: a frame no longer copies the whole text, and the places the code folds are worked out when the typing pauses.
- **Files come back after a login.** When Softcore reopens your windows, Rivet Edit opens the folder and the files it had open, with the same file in front.

## 0.7.0

Plugins can finish your words now, and the emoji in your code comments came out in color.

- Plugins can add completions, listed after the language server's, and words to the hover card under the server's.
- A plugin's settings can be a drop-down or a number in a range, and plugins written for this version take a changed setting without restarting. Each plugin gets a folder of its own for its files.
- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.
- Emoji show in color, in file names and in the editor, when a color emoji font, such as Noto Color Emoji, is installed.
- In the Retro style, a long page description in Preferences wraps onto a second line instead of running off the page's title.

## 0.6.0

A terminal under your code, plugins that can follow along, and six more languages to leave TODOs in.

- The side panel's Files, Search and Git tabs are icons now: a folder, a magnifier and a branch, with their names and shortcuts in the tooltip. The Git tab shows how many files changed in a small badge.
- Discard Changes, Stage and Unstage in the Git panel act on the file named and nothing else. Before, a name with `[`, `*` or `?` in it, like `pages/[id].tsx`, also discarded or staged files it matched as a pattern, such as `pages/d.tsx` and `pages/i.tsx`.
- Discard All leaves a Git repository inside the folder alone instead of deleting it with its history.
- Replace All, in the find bar and in Search, replaces only the matches it counted. An expression that can match nothing, like `x*` or `\s*`, no longer puts the replacement between every character.
- Format Document, Rename Symbol and quick fixes change only the text they were worked out for. If the file changed while the language server worked, nothing changes and Edit asks you to try again.
- Several changes a language server inserts at one place (like two `use` lines) keep their order.
- Extra cursors left past the end of the text after a reload or a replace no longer crash Edit.
- A language server that writes something other than its answers is stopped instead of taking Edit down.
- Move to Trash keeps tabs with unsaved changes open instead of closing them.
- The sidebar button in the toolbar no longer stays highlighted while the sidebar is open, so it looks like the other toolbar buttons.
- On X11 without libxkbcommon-x11, the app stops at start with the command that installs it, instead of crashing.
- Ctrl+Shift+Tab goes to the previous tab. Before, it went to the next one.
- **Your own keys.** Preferences' Keyboard page lists every action with its keys, and any of them can be changed: click a row and press the new keys. Reset puts one back, Reset All puts them all back, and the menus, Quick Actions, the start page and the tooltips show the keys you chose.
- **Ctrl+Alt+S saves every file, and Ctrl+Shift+S is Save As**, as in other editors. Ctrl+Shift+S saved every file before. The Keyboard page can put Save All back on Ctrl+Shift+S.
- Ctrl+PgUp goes to the previous tab, Alt+1 to Alt+9 go to a tab by its place, and Ctrl+Shift+T reopens the last closed tab.
- Ctrl+0 puts the code back to its usual size.
- F1 or Ctrl+? opens the Keyboard page. Commands is now called Quick Actions, as in the other Rivet apps.
- The Edit menu has Find, Replace and Search in Folder; the Go menu has Previous Tab and Go to Line; the Help menu has Keyboard Shortcuts.
- Keys with Ctrl no longer fire when Shift or Alt is held too, and letters follow your keyboard layout.
- **Glass** is a third style beside Modern and Retro: the window shows the desktop behind it, blurred, and Clarity, Blur, Tint and Edge adjust it for every Rivet app. Where the desktop can't blur behind windows, Glass stays mostly solid.
- **Opens more kinds of code.** Rust, C++, Java, Kotlin, Ruby, PHP, Lua, Nix, XML, YAML, SQL, CSV, Makefiles, Dockerfiles, logs and patches now offer Rivet Edit in your file manager's Open With.
- **Secondary text is easier to read.** Hints, subtitles and other quieter text now reach 4.5 to 1 contrast (WCAG AA) on every surface in Modern and Retro, in light and dark. In dark mode without a desktop color scheme, the main text is brighter too.
- The sidebar keeps its width while the Git view is open. Before, it widened a little every time the window redrew, as when the mouse moved, until it filled half the window.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels such as "Alpha" and "Edge" are soft round tags with no outline.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.
- **Tab indents without a frame.** Pressing Tab or Shift+Tab in a file no longer draws a big rounded outline over the code.
- **Plugins.** Turn them on in Preferences, Plugins. A plugin can format files and add commands to Quick Actions.
- The Formatters plugin comes with Edit and stays off until you turn it on: Format Document uses rustfmt, gofmt, Ruff, Black, shfmt, clang-format, Prettier or Taplo when you have them installed, with or without a language server.
- Format on save, in Preferences, Editor: Save formats the file with a formatter plugin first.
- **Rivet Edit speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese**, picked from the system's language: the window, menus, the quick panel, the Git panel, Vim's messages, Preferences, the shell plugin and the command line. The first translations were drafted by machine and are waiting for native speakers to review them. Your code and file names stay as they are.
- A Git list's heading too long for the sidebar ends in … and shows in full on hover, instead of running under its count, and the start page's columns widen to fit their longest row.
- **Plugins run in a sandbox.** A plugin's program sees its own folder and the files it's given, not the rest of your home. With bubblewrap installed, it also gets no network unless its row says Network. Without bubblewrap, the kernel's Landlock keeps it to its files, and on Linux 6.7 or later blocks its TCP connections too. Where neither works, a plugin waits until you let it run without a sandbox.
- A terminal panel under the editor: Ctrl+` shows and hides it, Ctrl+Shift+` opens another, and each one starts in the folder you have open, in your editor's font and colors.
- Open Terminal Here in the file tree now opens in that panel instead of a separate terminal window.
- While the terminal has the keyboard, keys like Ctrl+W, Ctrl+P and Ctrl+R go to your shell. Closing a terminal or quitting with a program still running asks first.
- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.
- **Y or N.** When closing a terminal or quitting would stop a running program, Y now goes ahead and N keeps it.
- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- **Plugins can follow along.** A plugin can now know when a file opens, changes, saves or closes. It can mark problems in the code, drawn and counted with the language server's, put its words in the status bar, run its commands on keys of its own (shown in Quick Actions), and change the open file as one step that Undo takes back. Your own keys always win over a plugin's.
- **Japanese and Chinese systems get a monospace font again.** Code and the terminal panel line up on the grid, where they could draw in a proportional CJK font before.
- Esc closes Preferences even when the editor or terminal had the keyboard.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.
- A file opened from the command line or another app gets the caret, so you can start typing without clicking first.
- In Aged Beige, the open file in the Git sidebar and the chosen row in Quick Open stay readable on their selection.

## 0.5.0

Rivet Edit learns some manners: AI assistants ask before they save, and Return never throws your changes away.

- **Menus on the panel.** With Rivet Shell's App Menu item on a panel, Rivet Edit's menus show there and the window leaves out its own menu bar and menu button. F10 opens them there. Take the item off the panel, or use another desktop, and the menu bar comes back at once.
- **Preferences looks like Rivet Shell's Settings.** The sidebar runs the window's full height, and each page has its title and a line on what it's for at its top.
- Rivet Edit no longer offers to open folders, so a folder opened by another program goes to the file manager instead of the editor. Rivet Files' right-click menu has Open in Rivet Edit for a folder.
- Saving settings keeps lines this version doesn't know, so going back to an older version no longer drops settings a newer one wrote.
- Find, folder search, the file tree, the Git panel's buttons and menus, and the questions before saving, renaming, discarding or deleting now look and behave as they do in the other Rivet apps. Return never confirms discarding changes or moving a file to the Trash.
- Notes about what just happened show along the bottom of the window, above the status bar, as in Rivet Notes.
- Opening a file while Rivet Edit is already running opens it in a tab of that window. A folder opens in it when no folder is open there yet, or in a new window when one is.
- Dropping files on the window opens them, under a highlight that says so, on Wayland too.
- Open Folder in New Window… is now called Open in New Window….
- After Rivet Edit stops because of a bug, it offers to report it the next time it starts.
- The toolbar's buttons, the tree's rows and the sidebar's width, and Preferences' Appearance, Keyboard and About pages are the shared ones. Some hints in Preferences are shorter.
- **"Save changes?"** asks in the same dialog as the other apps: Save, Don't Save in red, and Cancel (also Esc) to keep editing.
- **Help > About Rivet Edit** opens Preferences on its About page, not on Appearance.
- **AI Tools in Preferences.** A new page lists what AI assistants can do in Rivet Edit. You can turn assistants off, turn single tools off, and choose whether a change waits for your OK (on by default). Saving a file's whole text always asks.
- **The tools have the app's name in front.** For an AI program connected to `rivet-edit mcp`, the tools are now `edit_open_file`, `edit_apply_edit` and `edit_save` (they were `open_file`, `apply_edit` and `save`).
- **A Modern icon.** The app has a cleaner Modern icon beside its Retro one. The window, About and the launcher show the one for your style and change when it does.
- **Rivet Cloud is now Burrow Bubble.** Its page in Preferences has the new name. This computer's pairing carries over the first time the app reaches the server, so there's nothing to pair again.

## 0.4.0

- Rivet Cloud, the server you host yourself, is early and not released yet: the features below that use it need a server built from source or its edge image.
- **Rivet Cloud**: pair this computer with your own Rivet Cloud server on the Rivet Cloud page of
  Preferences and turn on Sync settings, and the look, code font, color scheme, indenting and Vim
  keys follow you to every paired computer. Recent folders and files stay on each computer. A cloud
  icon in the status bar shows how the last sync went, with Sync Now. If the server moves, Change
  Address… keeps the pairing, and Forget This Server… works even when the old server is gone.
- **Large files are quicker**: a file of 100,000 lines opens in a tenth of a second instead of
  over half a second and uses a seventh of the memory, and a keystroke in it takes about 3 ms
  instead of 20, so typing, Enter and Backspace keep pace however fast you go. Only the lines on
  screen are laid out and colored, so files up to 8 MB now get colors too. A screen reader can't
  replace the whole text at once yet.
- **A change from the keyboard**: Show Change, in the Git menu and the command list, opens the
  box a gutter mark opens on the change at the cursor, with its Revert button ready for the
  keyboard.
- **Folding**: the arrow beside a line number folds a function, block or list down to its first
  line, and the dots after that line open it again. Shift+Ctrl+[ and Shift+Ctrl+] fold and unfold
  at the cursor, Fold All and Unfold All are in the View menu, and Vim keys have zc, zo, za, zM
  and zR. Folds stay folded while you edit around them, and the cursor steps over them.
- **Expand Selection (Shift+Alt+Right)** selects the word at the cursor, then the expression,
  statement and block around it, one step each time. Shrink Selection (Shift+Alt+Left) steps back.
- **C++**: `.cpp`, `.cc`, `.hpp` and other C++ files get colors, folding and clangd. A `.h` file
  that uses C++ opens as C++.
- **Open File, Open Folder and Save As use the desktop's file picker.** Typing a path is still
  there in the command palette: Open Folder by Path… and Open File by Path…. Save As… is in the
  File menu for any tab. With no file picker on the desktop, Edit shows one of its own.
- **Modern or Retro**: Rivet Edit follows the desktop's style, chosen in Rivet Shell's settings, and
  Preferences → Appearance → Style can keep it Modern or Retro on its own. Retro draws the code card,
  the sidebar, the find bar, the Git panel, the quick panel, suggestions, menus and Preferences with
  square 4 px corners, quiet ink outlines and hard shadows, as on Rivet's website, with full ink for
  what you choose, press or point at. Section names sit on tags, and Preferences shows Rivet's own
  symbols. For full ink everywhere, set Retro to Loud on the Appearance page of Rivet Shell's settings.
- **Suggestions from a language server that's still starting**: suggestions asked for while the
  server starts or loads the project arrive once it's ready, so a fresh Rust project gets
  rust-analyzer's list as you type. Servers that send part of a list are asked again as you
  type on, so nothing is missed.
- **Snippets with tab stops**: a suggestion such as a function call puts in its arguments as
  placeholders. Tab and Shift+Tab move between them, and the last Tab goes to where the snippet
  ends. Suggestions that need an import add it at the top of the file.
- **Documentation beside the suggestions**: the selected suggestion's documentation shows next to
  the list, and typing a call's arguments shows its parameters above the line, the current one
  underlined.
- The file's own words stay in the list after the server answers, after the server's
  suggestions. The list opens below the line you're typing on, or above it near the bottom of
  the window, so it never covers what you type.
- **Rename Symbol (F2)**: renames a name everywhere the language server finds it, and shows
  every changed line before anything changes. Files that aren't open open in tabs with the
  changes, unsaved.
- **Format Document (Shift+Alt+F)** formats the file with the language server, and **Quick Fix
  (Ctrl+.)** lists its fixes and refactorings for the cursor's place. Both are in the right-click
  menu and the command list.
- Enter keeps the line's indentation.
- Hover shows formatted documentation: code in its colors, headings, lists and links, with no
  stray backticks or `---` lines.

- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.
- Preferences and the other windows inside Rivet Edit stand out from the app behind them in every color scheme.
- **Right-click keeps your selection.** Cut and Copy in the editor's right-click menu work on what you selected, instead of being unavailable after the click moved the cursor.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.
- **Your desktop's colors on the web.** While this computer is paired with Rivet Cloud, Rivet Edit sends the desktop's colors to your server when they change, so the web app and your phone can follow them (Preferences, Look, "Follow NAME's Desktop"). Only the colors are sent, and nothing is sent from a computer that isn't paired.
- **Tools for AI assistants.** `rivet-edit mcp` lets an assistant read a text file, replace exact text in it and save a whole file, with no window open. An edit is saved as it's made.

## 0.3.2

- **Large files stay quick**: an open file no longer costs time on every frame in proportion to
  its size, typing holds far less memory, and a window left alone with a file open stays idle
  instead of redrawing every few seconds. The language server hears about typing once you pause.
- **Files over 8 MB or 200,000 lines don't open**, with a note saying so, instead of using
  several gigabytes of memory or running out. Find in Files still searches them.
- An idle window follows desktop color changes right away.

## 0.3.1

- **A new icon**: a blue card of code with a cursor, drawn in the website's colors with a plum outline and a hard shadow.
- **Return in a question presses the highlighted button**: Save, Replace, Discard and Move to
  Trash answer to Return. Tab moves between the buttons, and Return on Cancel cancels.

## 0.3.0

- A Rivet color theme, in Rivet's own pink, blue and yellow.
- Rivet Shell's Edit plugin: your five most recent folders on the panel and in the launcher
  (`@edit`), each opening in a new window (turn it on in the shell's Settings, Plugins).
- A new icon in Rivet's pink, to match the rest of the apps and the website.

## 0.2.0

- Drag a tab to move it: it lifts and follows the pointer with a glow, the
  tabs it passes slide aside, and it glides into place when let go. Dragging near either end of
  a full strip scrolls it.
- Several windows, each its own workspace: New Window (Shift+Ctrl+N), Open Folder in New Window,
  and Open in New Window on a folder in the sidebar; also from the app launcher.
- Large files scroll and repaint smoothly: the laid-out text is kept between frames instead of
  being rebuilt and looked up again each time, and only the line numbers on screen are drawn.
- Typing in a large file no longer waits for its colors: they're worked out on another thread,
  and until then the old ones move along with the edit. A large file opens at once, colored a
  moment later.
- Undo and redo of its own (Ctrl+Z, Shift+Ctrl+Z or Ctrl+Y, Vim's u and Ctrl+R, and in the Edit
  menu): typing undoes a word at a time, every command (moving lines, commenting, several
  cursors, replace, Vim's changes) is a step of its own, and undo brings every cursor back.
  Each step keeps only what changed, not a copy of the file.
- Line height for the code (Preferences → Editor → Text), from 1.00× (as the font sets it) to
  2.00×. The extra space is shared above and below each line.
- Git, in the spirit of VS Code's and Zed's:
  - A Git panel in the sidebar (Shift+Ctrl+G) lists merge conflicts, staged changes and changes
    not staged yet. Hover a file to stage, unstage or discard it, or a section to do all of its
    files.
  - Write a message and commit (Ctrl+Enter); with nothing staged, Commit All stages everything
    first. You can also amend the last commit or undo it.
  - The branch shows in the panel and the status bar, with how far it is ahead of and behind
    its upstream. Click it to switch branch, or type a new name to make one.
  - Sync (pull, then push), fetch, pull, push and publishing a new branch are in the panel's
    more menu, the Git menu and Commands. A folder that isn't a repository gets an Initialize
    Repository button.
  - The tree colors changed files and shows their letter (M, A, U, D), with a dot on folders
    that hold changes.
  - The gutter marks lines added, changed and deleted since staged, including edits not saved
    yet. Click a mark to see the old lines, revert that change, stage just it, or step to the
    next one (Alt+F5, Shift+Alt+F5).
  - The git work is the new shared `rivet-git` crate, which has no user interface, so a Git app
    can be built on it later. It runs the `git` program, so your own config, hooks, credentials
    and signing all apply.

## 0.1.0

The first version.

- Open a folder as the workspace, or single files; a tree with faint guides, and tabs.
- Tree-sitter highlighting for Rust, Python, JavaScript, TypeScript, TSX, JSON, shell, C, Go,
  HTML, CSS, TOML and YAML, in the theme's colors; the shared highlighter for other files.
- Go to File (Ctrl+P, fuzzy), Commands (Shift+Ctrl+P) and Go to Line (Ctrl+G), on Rivet's quick panel.
- Line numbers, word wrap, Tab as spaces, code font and size, a status bar with line, column and language.
- Safe saving, reloading files changed elsewhere, and questions before losing changes.
- 39 editor color themes (One Dark, Dracula, Catppuccin, Gruvbox, Solarized, Tokyo Night, GitHub,
  Rosé Pine…), previewed live from Commands → Color Theme, or the app's own colors.
- A right-click menu in the sidebar: new file or folder, rename, move to the Trash, copy the path,
  search in a folder, open in the file manager or a terminal, collapse all, reload.
- A right-click menu in the editor: Go to Definition, Find References, Back / Forward, cut, copy,
  paste, select all, matches, comment out, find and search the folder for the word.
- Go to Definition (F12, Ctrl+click), Find References (Shift+F12), what a name is when the
  pointer rests on it, and Back / Forward (Alt+Left / Alt+Right), from the language's server;
  without one, Go to Definition finds `fn` / `def` / `class` / `struct`… by name in the folder.
- Vim keys (Preferences > Editor): Normal, Insert, Visual and Visual Line modes, counts,
  operators with motions and text objects, registers, `.` repeat, search, and `:` commands
  (w, q, wq, x, a line number, s///). A block cursor, and the mode in the status bar.
- Esc no longer takes the keyboard away from the editor.
- File and folder icons by type (Material Design Icons), each kind in its own color leaning a
  little toward the accent; Preferences > Appearance > Icons can switch back to the icon theme.
- Suggestions as you type (Ctrl+Space any time) and errors underlined, from the language's
  server when one is installed (rust-analyzer, clangd, pyright, typescript-language-server,
  gopls…), else from the file's own words.
- The language and the indentation (tabs or spaces, and how many) are told from each file and
  shown in the status bar; click either to change it, or to convert the indentation.
- A new start page (Start and Recent side by side, with icons and keys) and Preferences laid
  out like the other Rivet apps: pages for Appearance, Editor, Window, Keyboard and About.
- Faster folder search: several threads at once, a newer query stops the old one, pictures and
  other binaries skipped, and only the result rows on screen drawn.
- Find and replace (Ctrl+F, Ctrl+H; case, whole words, regular expressions), and search and
  replace across the folder (Shift+Ctrl+F) in the sidebar.
- Multiple cursors (Ctrl+D, Shift+Ctrl+L, Alt+click, Ctrl+Alt+Up/Down) and VS Code's line keys:
  move, copy, delete, comment, indent, new line above/below, select line.
- Preferences for the look, the editor and the window; `--install-desktop-entry`.
