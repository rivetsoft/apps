# Changelog

## 0.13.0

- **One line for the AI tools in Rivetsoft's apps.** `rivet-notes mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Preferences copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.
- **Your comments stay put.** Rivet Notes keeps the comments and blank lines you write in its settings file when it saves. Saving used to throw them out.
- **No false crash window.** Rivet Notes no longer says it closed unexpectedly when its `--help` or `--version` output isn't read, as in `rivet-notes --help | true`.

## 0.12.0

- A window with the keyboard in a text field no longer redraws itself many times a second while an input method (fcitx5, IBus) runs.
- A plugin command chosen from Quick Actions works on the text you had selected, so Change Case no longer asks you to select some text first.
- The style choice in Preferences wraps onto a second row in a narrow window instead of being cut off.
- Code blocks and tables that other notes link to now show how many links they have, as bullets and paragraphs already do.
- Peek lists the links to a block under that block, and clicking the block scrolls to it.
- A link to a block that moved to another note still finds it: the hover card shows where it is now, and following the link takes you there.
- Back and forward put a note back where you had scrolled it.
- When you're zoomed into a bullet, Ctrl+A in its title selects the title, and pressing it again selects everything under it.
- In the Retro style, the breadcrumb's × is a sticker like the other buttons.
- In Japanese and Chinese, the keys in a button's tooltip sit in full-width brackets, as they already did in Calendar, Cinema and Reader.
- A plugin's command opens notes in the vault only, wherever the path it names really leads.
- The plugin sandbox now keeps a plugin's program away from your terminals, your session's keyring, and devices such as the microphone.
- A plugin that prints without end, or stops reading what the app sends it, no longer makes the app use more and more memory.
- A plugin turned off in another app, Rivet Manager or rivetctl stays off when a plugin here saves something.
- In Aged Beige, what the pointer is on shows again: a tab's close button and the rows of pop-up lists and side panels were drawn in the window's own color under the pointer, so nothing stood out.
- In Aged Beige, the search field is sunk into the window like the style's other fields, where it was a flat box with a soft shadow.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- In Aged Beige, the close button of Preferences rises like the style's other flat buttons when pointed at and presses in while held, where it lit up as a red disc.
- In Chinese, the keys in the sidebar tabs' tooltips sit in full-width brackets, as they do in the other apps.
- Get Plugins shows each plugin's cover beside it. Covers are kept on your computer for a week, so they still show offline.
- **Journal blocks are out of alpha.** They're a regular module now, with no Alpha tag on the Modules page of Preferences, and still off until you turn them on.
- **From Rivetsoft.** The About page in Preferences now says who the app is from.
- **Rivetsoft's apps.** The help line for the vaults command now calls them Rivetsoft's other apps.

## 0.11.0

Get plugins without leaving your notes, and AI tools that stay inside your vaults.

- AI tools reach only notes (Markdown files) inside the vault a call names: a path with `..`, or a file that isn't a note, is refused.
- The question before an AI tool's change lists every argument, each cut on its own when long, so a long one can't push another out of view.
- AI tools work only in vaults you have opened in Rivet Notes. A folder that isn't one is no longer read or written.
- The Plugins page in Preferences has a Get Plugins tab: the plugins in the list for Rivet Notes, each with what it may see and change, to install or update without leaving the app. What you install stays off until you turn it on.
- A link in a note to a file opens only when the file is inside the vault and opening it can't run it. A link to another app's own kind of address (`zotero:`, `obsidian:`) asks first, with a box to always open that kind. Web, mail, phone and map links open as before.

## 0.10.0

Plugins can turn a code block into a chart now. Your emoji also showed up in color.

- **Plugins can draw code blocks.** A fenced block in a language a plugin knows, like `chart`, shows the plugin's drawing (rows, bars, a tree) in live preview and reading view, and goes back to code while the cursor is in it.
- Plugins can add suggestions where `[[` and `#` suggestions show, a card of their own when you point at a link or tag, and links and tags of their own that show in backlinks, the graph and the tags list.
- A plugin's settings can be a drop-down or a number in a range, and plugins written for this version take a changed setting without restarting. Each plugin gets a folder of its own for its files.
- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.
- Emoji show in color, in note names and in notes, when a color emoji font, such as Noto Color Emoji, is installed.

## 0.9.0

Plugins move into your notes, and the first one judges your long sentences. Plus six more languages.

- **Plugins.** Turn them on in Preferences, Plugins. A plugin can add a card to Peek, commands to Quick Actions, and templates to New from Template and Insert Template.
- The Readability plugin comes with Notes and stays off until you turn it on: a card in Peek with how easy the open note is to read, its long sentences and the words it leans on. It needs Python 3.
- **Rivet Notes speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese**, picked from the system's language: the window, menus, Preferences, the Todos page, the shell plugin and the command line. The first translations were drafted by machine and are waiting for native speakers to review them. Your notes, and the names of the folders Notes makes for them, stay as they are.
- **Plugins run in a sandbox.** A plugin's program sees its own folder and the files it's given, not the rest of your home. With bubblewrap installed, it also gets no network unless its row says Network. Without bubblewrap, the kernel's Landlock keeps it to its files, and on Linux 6.7 or later blocks its TCP connections too. Where neither works, a plugin waits until you let it run without a sandbox.
- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.
- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- **Plugins can follow along.** A plugin can now know when a note opens, changes, saves or closes. It can put its words in the status bar, run its commands on keys of its own (shown in Quick Actions), and read and change the open note, with each change one step that Undo takes back. Your own keys always win over a plugin's.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.
- In Aged Beige, text on a selected row or button uses the selection's own color, so it stays readable on the accent.

## 0.8.0

Notes catches your typos now, and the graph stops wobbling when you poke it. Plus keys you can change, and Glass.

- **Spell check.** Misspelled words get a wavy underline as you type, checked with the dictionaries already on your computer (the ones Firefox and LibreOffice use) in your system's language. Right-click one for suggestions, Add to Dictionary or Ignore. Code, link addresses, wiki links, tags and frontmatter are left alone. Words you add are shared with other apps that use Enchant, such as GTK apps. Preferences → Editor → Spelling turns it off or picks another language.
- **A calmer graph.** Dragging a dot in the Graph view is calm now: the dot follows the pointer, stays where you drop it, and only its neighbors ease after it before everything comes to rest in about half a second. The rest of the graph no longer shuffles around or keeps moving for seconds, the view no longer zooms out from under the pointer while you drag, and a graph at rest stops redrawing.
- **Every journal bullet has a menu.** Every bullet now has its own menu and can be selected and zoomed into, not only the ones with bullets under them. On the line you're typing on, click its list mark to select it, or right-click it for the menu. Tasks and signifiers do the same from their box: right-click for the menu, Ctrl+click to zoom in. A plain click on a task's box still ticks it.
- **A block's right-click menu is a menu again.** Right-clicking a bullet's list mark (or Shift+F10 on it) shows flat rows like the text's own menu, instead of a stack of outlined buttons.
- **Menu rows stay on one line.** A long row such as Copy Bullet Link widens the menu instead of wrapping under its shortcut.
- **Tab in a note draws no frame.** Pressing Tab or Shift+Tab while writing no longer outlines the whole note.
- **Your own keys.** Preferences' Keyboard page lists every action with its keys, the formatting keys among them, and any of them can be changed: click a row and press the new keys. Reset puts one back, Reset All puts them all back, and the menus, Quick Actions and the tips show the keys you chose.
- **Shift+F9 switches between folders and tags**, beside F9 for the sidebar. It was Ctrl+T, which is New Tab in the other apps.
- F5 reloads the vault, as the View menu always said, and Ctrl+Q closes the window.
- F1 or Ctrl+? opens the Keyboard page, and the Help menu has Quick Actions and Keyboard Shortcuts.
- Keys with Ctrl no longer fire when Shift or Alt is held too, letters follow your keyboard layout, and the list keys (Ctrl+Shift+7, 8 and 9) work on keyboards where Shift and a digit type a symbol.
- With super todos off, Ctrl+Shift+T no longer switches folders and tags.
- **Glass** is a third style beside Modern and Retro: the window shows the desktop behind it, blurred, and Clarity, Blur, Tint and Edge adjust it for every Rivet app. Where the desktop can't blur behind windows, Glass stays mostly solid.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels such as "Alpha" and "Edge" are soft round tags with no outline.
- **Secondary text is easier to read.** Hints, subtitles and other quieter text now reach 4.5 to 1 contrast (WCAG AA) on every surface in Modern and Retro, in light and dark. In dark mode without a desktop color scheme, the main text is brighter too.
- Preferences stays on top of the notices along the bottom of the window, which used to draw over it.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.
- On X11 without libxkbcommon-x11, the app stops at start with the command that installs it, instead of crashing.

## 0.7.1

- The live/source mode button moved from the window's toolbar to the note's breadcrumb line, beside the reading view's eye (or beside the title when breadcrumbs are off). It still switches every note; with no note open, use View → Live Mode or Quick Actions.

## 0.7.0

Templates for the notes you write every week, and a graph for the ones you forgot you wrote. Plus Zen mode, links to any block, and fixes so what you type stays where you typed it.

### New

- **Templates.** Notes in the vault's `Templates` folder are templates (the folder can be changed on the Modules page of Preferences). New Note from Template (Ctrl+Alt+N) makes a note from one in the current folder, and Insert Template (Shift+Ctrl+I) puts one into the open note at the caret. Both list the templates in the quick panel.
- **Daily notes can use a template**, chosen on the Modules page of Preferences.
- Templates fill in `{{date}}`, `{{time}}`, `{{title}}` and `{{date:FORMAT}}` the way Obsidian's Templates plugin does, so a vault's templates work in both apps. `{{cursor}}` marks where the caret goes, and `{{NAME}}` or `{{prop:NAME}}` puts in any property of the note.
- Templates stay out of search, the tags list and the Todos page, and their folder has its own icon in the sidebar.
- **A graph of your vault.** Ctrl+G, View → Graph or the Graph button in the toolbar's top right, beside Peek, shows every note as a dot and every link as a line. Point at a note to light it and its neighbors, click to open it, or Ctrl+click to open it and keep the graph. Drag to pan, scroll or pinch to zoom, and drag a dot to move it.
- The graph's bar switches between the whole vault and the open note with the notes 1 or 2 links away, finds a note by name, and chooses what it shows: tags as nodes, notes without links, templates, daily notes, and colors by folder.
- Peek has a Graph card with the open note and its neighbors, and a button that opens it full size.
- The graph keeps up as you write: new, renamed, linked and deleted notes move only their own dots.
- **Links to any block.** Right-click a paragraph, quote, code block or table for Copy Block Link, or a heading for Copy Heading Link. IDs go where Obsidian puts them, and live mode and the reading view hide them.
- Typing `[[Note#` lists that note's headings, and `[[Note#^` (or some of a block's words) lists its bullets, paragraphs, quotes, code blocks and tables, matched the way Quick Open matches. Picking a block with no ID gives it one in its note and links it.
- Shift+Ctrl+L copies a link to the block at the caret. The right-click menu and the Keyboard page show the key.
- Pointing at a link to a block or heading shows where it is and its first lines. A link whose block is gone is drawn faintly with a dotted line under it.
- Renaming a heading takes the links to it along, across the vault, and says how many changed. Undo puts the heading and the links back.
- **Zen mode** (F12, or View → Zen Mode): only the note, full screen, its text in a centered column. The sidebar, Peek, the toolbar, the status bar, the breadcrumbs and the properties step aside, and everything else still works, Quick Open and Quick Actions included. F12 or Esc leaves it (Esc zooms out first), and so does the Leave Zen Mode button on the bar that comes down from the top edge.
- Preferences → Editor → Zen mode can dim all but the paragraph you're writing. It's off until you turn it on.
- **Colored headings** (Preferences → Appearance → Headings, off by default): each heading level gets its own color from your theme, the accent for the top level and the palette's other colors below it. They follow the desktop's colors as they change, show in live mode and the reading view, and are always dark or light enough to read.
- In live mode, a link with its own words (`[[Note|words]]`) shows just those words, not what it points to, and leaves no gap in front of them. Clicking it still opens the note.
- Ctrl+[ and Ctrl+] (or the mouse's side buttons) go back and forward through the notes you've seen.
- `rivet-notes` opens a note file given on the command line, in its vault.
- **Journal blocks**, an alpha module, off by default: turn them on in Preferences → Modules. Any list becomes an outliner block between your paragraphs. Bullets indent, move, fold and zoom with an outliner's keys, carry bullet-journal signifiers (`- [>]` migrated, `- [<]` scheduled, `- [-]` cancelled, `- [o]` event), hold headings, quotes, pictures, code and tables, and get links of their own (`[[Note#^id]]`). Folds stay out of the note's file, and the Keyboard page in Preferences lists the keys.

### Changed

- Properties read as plain text until you point at them: a value's box shows when you hover or click it, and "+" for another tag or item appears on the row you're pointing at. Each property sits on one line, in the note and in Peek alike, and Peek stacks a row only when it's too narrow. A value too long for its row ends in "…" and shows in full when you point at it.
- Peek's Properties card edits a note's properties with the same editor as the Properties block above the note: typed rows, tag chips, dates with a calendar, adding, renaming and removing.
- The reading view (Ctrl+Space) is a proper window now: a title bar with the note's name and a close button, rounded corners and a shadow, and the page in a readable column. The note beside it stays editable.
- The reading view's button moved from the window's toolbar to the right end of the note's breadcrumb line (or beside the title when breadcrumbs are off), so it sits with the note it shows.
- The sidebar and Peek buttons in the toolbar no longer stay highlighted while their panel is open. They look and behave like the other toolbar buttons.
- The sidebar's Folders and Tags tabs are icons now: a folder and a tag, with their names and Ctrl+T in the tooltip.
- The slash menu and link suggestions stay inside the note's page: under the line when there's room, over it otherwise, and on the roomier side with a list that scrolls when neither fits. They no longer cover the toolbar or the menu bar in a small window.
- The slash menu, link suggestions and quick panels name their keys the same way: "Up/Down choose · Enter add · Esc close".
- A vault with no notes says so, with a New Note button, instead of asking you to pick a note on the left. With the sidebar hidden, the empty page points to Ctrl+P.
- The template pickers say where templates come from when the vault has none, instead of showing an empty list.
- Peek's Show properties is a checkbox, a folder with nothing in it has no triangle, and the live and source button stays off until a vault is open, like the buttons beside it.

### Fixed

- Undo after opening another note no longer brings back the last note's text.
- A note changed by another program, an AI tool or sync while you type is no longer saved over: both changes are merged, or your version is kept as a conflict copy beside it.
- A note that couldn't be saved stays open with what you typed, instead of being dropped when you open another note, switch vaults or move it to the Trash. Closing the window stops once to say so; close it again to quit without saving.
- Saving a note writes its properties back as they were, comments and quotes included, and rewrites only the properties you changed. Lists written without indenting, list items with commas and `[[links]]` in properties read correctly.
- Sync sends a note saved while it was uploading, and no longer writes over a change made while a note downloads.
- Sync stops with an error when a folder can't be read, instead of deleting its files on the server.
- One file the server refuses no longer stops the rest of the vault from syncing.
- A note titled with a leading dot is no longer hidden from Notes and sync.
- A property's text box keeps its text clear of its outline while you type in it.
- With Preferences or the reading view open over a note, the note no longer reacts to the pointer underneath: no line handle, fold arrow, node ring, hover card or hand cursor shows through, and a click there can't tick a box or select a bullet. The format bar, link and slash suggestions and a todo's panel wait until the window closes.

## 0.6.0

Notes in a vault synced with Burrow Bubble share by link now, and AI assistants ask before they scribble in your vault.

- **Share a note by link from Notes.** When a vault syncs with Burrow Bubble, a note's right-click menu has Share…, with the same panel as the web app: turn the link on, copy it, choose when it expires, make a new one or turn it off. Anyone with the link reads the note on a page of your Burrow Bubble server. Vaults that don't sync don't show it, and when Rivet Notes reaches the server at localhost, the switch is off.
- **Menus on the panel.** With Rivet Shell's App Menu item on a panel, Rivet Notes' menus show there and the window leaves out its own menu bar and menu button. F10 opens them there. Take the item off the panel, or use another desktop, and the menu bar comes back at once.
- **Preferences looks like Rivet Shell's Settings.** The sidebar runs the window's full height, each page has its title and a line on what it's for at its top, and a search field finds a page when there are many.
- **Bold text is bold with variable fonts.** With a variable font such as Adwaita Sans, bold text and headings were drawn in the regular weight. They now use the font's real bold.
- Saving settings keeps lines this version doesn't know, so going back to an older version no longer drops settings a newer one wrote.
- The note and Todos search fields, the sidebar's rows and menus, and the New Note, New Folder, Rename and Move to Trash questions now look and behave as they do in the other Rivet apps. Return never moves a note to the Trash; it keeps it.
- When a note changes on disk while you have unsaved changes, the question offers Keep Mine and Load Theirs. Esc and Return keep yours.
- Dropping files on a note shows the shared drop highlight.
- The toolbar's buttons, the sidebar's width, the spinners and Preferences' Appearance, Keyboard and About pages are the shared ones. Some hints in Preferences are shorter.
- **Property types and due dates** use Rivet's own symbols for text, numbers, yes or no, dates and lists.
- **AI Tools in Preferences.** A new page lists what AI assistants can do in Rivet Notes. You can turn assistants off, turn single tools off, and choose whether a change waits for your OK (on by default). Writing a note's whole text always asks.
- **The tools have the app's name in front.** For an AI program connected to `rivet-notes mcp`, the tools are now `notes_list_vaults`, `notes_search`, `notes_open_note`, `notes_write_note` and `notes_tick_todo` (they were `list_vaults`, `search`, `open_note`, `write_note` and `tick_todo`), the same names rivetctl and a Rivet's computer use.
- **A Modern icon.** The app has a cleaner Modern icon beside its Retro one. The window, About and the launcher show the one for your style and change when it does.
- **Rivet Cloud is now Burrow Bubble.** Its page in Preferences has the new name. This computer's pairing carries over the first time the app reaches the server, so there's nothing to pair again.

## 0.5.0

- Rivet Cloud, the server you host yourself, is early and not released yet: the features below that use it need a server built from source or its edge image.
- **Rivet Cloud**: pair this computer with your own Rivet Cloud server on the Rivet Cloud page of
  Preferences, then turn on sync for a vault, or Sync vaults for all of them, and it stays the same
  on every paired computer and in the server's phone app. Notes sync a few seconds after you save
  and every few seconds while the window is open. A note changed on two devices is merged, even
  when both added lines at the same place; only when both changed the same lines is yours kept
  beside it as a conflict copy. A note removed on another device goes to this computer's Trash, and
  a vault you don't turn on never leaves the computer. Sync settings carries Notes' look, fonts and
  editor choices to every paired computer too. A cloud icon in the status bar shows how the open
  vault last synced, with Sync Now. If the server moves, Change Address… keeps the pairing, and
  Forget This Server… works even when the old server is gone.
- **Rivet memories as a vault.** When Riveting is on this computer, or your Rivets are on Rivet
  Cloud, Notes asks once whether to add your Rivets' memories as a vault called Rivet memories;
  Don't Add is remembered, and Add Rivet Memories on the Vaults page of Preferences adds it later.
  Each Rivet's and each room's memory is a note there, and a Rivet reads what you change on its
  next turn. A line you write anywhere in the file is a line the Rivet remembers, lines under a
  Pinned heading stay pinned, and properties you add, such as tags, stay when the Rivet next writes
  the note. A memory you make longer than 4 KB keeps every line, but its Rivet adds nothing more to
  it until you or the Rivet take lines out, and the note says so.
- **Vaults shared with you.** When someone on your Rivet Cloud server shares a vault with you, it
  shows under Shared with me on the Vaults page of Preferences. Choose Add to Notes and it syncs
  like your own. In a vault shared to read, a note you change keeps the server's copy and saves
  yours beside it on this computer only. If they stop sharing, sync stops and your copy stays.
- The View menu and the hamburger menu say Menu Bar, and the todo panel's buttons are Edit Text and Make Plain Todo.
- **Tick todos from the keyboard**: on the Todos page, Space ticks the task that has the keyboard,
  and on the board Left and Right move its card to the next column.
- **Open Folder as Vault** shows Rivet's own folder picker when the desktop has none, in place
  of a field to type the folder in.
- **Modern or Retro**: Rivet Notes follows the desktop's style, chosen in Rivet Shell's settings, and
  Preferences → Appearance → Style can keep it Modern or Retro on its own. Retro draws the quick panel,
  Preferences, menus, buttons and selected items with square 4 px corners, quiet ink outlines and hard
  shadows, as on Rivet's website, with full ink for what you choose, press or point at. For full ink
  everywhere, set Retro to Loud on the Appearance page of Rivet Shell's settings.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.
- Preferences and the other windows inside Rivet Notes stand out from the app behind them in every color scheme.
- **Choose which vaults AI can read.** For each vault that syncs with Rivet Cloud, the Vaults page in Preferences has AI can read it, and a vault AI can't read is tagged Hidden from AI. The Rivet Cloud page has Allow AI providers to access my data, which sets every vault at once. Vaults are hidden from AI until you turn them on. Your Rivets always read the Rivet memories vault, and AI agents never do.
- Checkbox items are called todos everywhere in Rivet Notes: the Todos page, the menus, the panel and its notifications.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.
- **The text menu works on what you selected.** Copy and Cut in the right-click menu now copy the selected text, and Paste and Delete replace it, instead of the selection being dropped when you click the menu.
- A note changed on two devices can be resolved in Notes. The sync popover lists each one with a Resolve button, and the note shows a banner. Resolve puts the two versions side by side with the parts that differ marked: keep one, keep both, or tick the parts to keep from each.
- When the two versions are the same, or one has everything in the other, Resolve settles it at once, and Resolve All does that for every such note.
- Nothing is lost by resolving: what isn't kept goes to the Trash, Undo puts both versions back, and the result syncs to your other devices.
- **Your desktop's colors on the web.** While this computer is paired with Rivet Cloud, Rivet Notes sends the desktop's colors to your server when they change, so the web app and your phone can follow them (Preferences, Look, "Follow NAME's Desktop"). Only the colors are sent, and nothing is sent from a computer that isn't paired.
- **Tools for AI assistants.** `rivet-notes mcp` lets an assistant list your vaults, search them by words or tag, read and write notes, and check or uncheck todos, with no window open.

## 0.4.2

- An idle window follows desktop color changes right away.

## 0.4.1

- **A new icon**: a yellow notepad on spiral rings, in place of the folder, drawn in the website's colors with a plum outline and a hard shadow.
- **Return in a question presses the highlighted button**: Move to Trash and Keep Mine answer
  to Return. Tab moves between the buttons, and Return on Cancel cancels.
- Rivet Notes no longer closes with a crash report when a note has an ellipsis (…), an
  accented letter, an emoji or any other letter outside plain English.

## 0.4.0

- **Paste a picture into a note**: a picture copied from a screenshot tool or a browser is saved
  in the attachments folder and shown where the cursor is. Picture files copied in a file manager
  are added the same way.
- **Crash reports**: if Rivet Notes closes unexpectedly, a report is saved on your computer and
  shown the next time it starts, with personal details left out. Nothing is sent unless you
  choose Report on GitHub, which opens an issue for you to check and send.
- A new icon in Rivet's pink, to match the rest of the apps and the website.
- **Open Folder as Vault uses your desktop's folder picker**, so you choose a folder that
  exists instead of typing its path. Typing a path is still there for desktops without a picker.

## 0.3.0

- Rivet Shell's Notes plugin: open tasks and the latest notes on the panel, New Note in the
  launcher (and `@notes` to find a note by name), and a notice when something is due today (turn it on in the shell's Settings,
  Plugins).
- `rivet-notes FOLDER --note PATH` opens the window on a note, and `rivet-notes new [--vault
  FOLDER] [TITLE]` makes a note and opens it.

## 0.2.0

- Code blocks take Rivet's own code colors (a color for keywords, strings, numbers, functions
  and types), leaning toward your desktop's colors and accent, the same as Rivet Edit and Rivet
  Terminal: distinct, familiar colors that still sit in your theme.

## 0.1.0

The first version.

- Vaults: any folder of Markdown notes; switch between them from the menu.
- Live and Source editing modes, and a reading view (Ctrl+Space).
- Typed properties from the frontmatter, with a calendar for dates.
- Links between notes (`[[Note]]`), backlinks in Peek, links kept up to date on rename.
- Folders and tags in the sidebar (tabs or stacked), with faint tree guides; drag notes between folders.
- Slash menu, line dragging, a formatting bar over selections, Markdown shortcuts (Ctrl+B and more).
- Quick Open (Ctrl+P) and Quick Actions (Shift+Ctrl+P).
- Attachments: files dropped on a note are copied into the vault and linked; pictures show in place.
- Modules: Daily notes (Ctrl+D) and Super todos, with a Todos page as a list or a board.
- Peek (F11): display, links, file details and dates; the Todos page has its own.
- Follows the desktop's colors, fonts and icon theme; Rivet's own icon kit by default.
- `--install-desktop-entry` adds Rivet Notes to the app launcher.
