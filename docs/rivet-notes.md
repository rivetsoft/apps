# Rivet Notes

> **Early alpha.** Rivet Notes is not ready for daily use: things are missing, change without
> notice, or break.

Markdown notes kept in plain folders, built on the same shared parts as Rivet Files and Rivet FTP
(theme and desktop colors, icons, fonts, in-app windows, Markdown coloring). It's an original app
in the same family as other folder-based note apps.

**Status:** getting ready for a first version (0.1.0). Screenshots: `utilities/rivet-dev notes-screenshots`. Open the window with `rivet-notes` (or `rivet-notes FOLDER`).

## Vaults

A vault is any folder. Its `.md` files are the notes, and its sub-folders are their folders.
Nothing is added to the folder: no database, no hidden settings. Folders and files whose names
start with a dot (`.git`, `.obsidian`) are left out. Switch vaults from the button at the left of
the toolbar, or with File → Switch Vault. Preferences lists your vaults (Forget takes one off
the list and leaves the folder alone).

## Notes

- **Frontmatter**: the `---` block at the top of a note is shown as **Properties**, each
  with a type: Text, Number, Checkbox, Date (with a calendar), List, Tags (chips) or Link (with an
  open button). The type is worked out from the value; click a property's name (or right-click it)
  to change its type, rename or remove it. *+ Add property* asks for a name and a type. The
  block folds from its header. `title` (the heading) and `created` (in Peek's dates) stay in
  the file but aren't listed. The file stays plain YAML. Nested values are kept exactly as
  written and shown read-only.
  Saving writes back only what changed in the block; the rest of the file is untouched.
- **Tags** come from the frontmatter (`tags: [a, b]` or a `- item` list) and from `#tags` in
  the text (not inside code).
- **Browse** by folder (a tree that folds) or by tag (each tag with its notes, plus Untagged).
  The sidebar holds panels (Folders, Tags). Drag a panel's title onto another panel to make
  them tabs, or to its top or bottom edge to stack them, each in its own pane with a divider to
  drag. The ⋯ menu, View and Preferences → Sidebar have the same choices; Ctrl+T switches tabs
  (or folds the last pane when they're stacked).
  Search finds titles, paths, the first line and tags; `#name` searches tags only.
- Notes save a second after you stop typing, and with Ctrl+S. A note changed by another program
  is reloaded, or you're asked if you had unsaved changes.
- Drag a note (or a folder) onto a folder to move it there, or onto the empty space below the
  folders to move it to the top of the vault.
- New notes get `title`, `created` and `tags`. Delete moves notes to the desktop's Trash.

- **The title** at the top of a note can be edited in place: Enter or clicking away keeps it,
  Esc puts it back. A note's title is its `title` property, else its file name (the same in
  the sidebar and the editor); headings in the text are just headings. Changing it updates where it came
  from and renames the file to match.
- **Breadcrumbs** above the title show the vault, folders and file. View → Breadcrumbs (or Preferences → Appearance → Window)
  hides the bar.

## Links between notes

Link a note with `[[Note name]]` (also `[[Note|shown text]]` and `[[Note#Heading]]`); Markdown
links to `.md` files count too. A link finds its note by path, file name or title.

- **Typing `[[`** lists matching notes; Up/Down choose, Enter or Tab puts the link in (with
  its `]]`), Esc hides the list.
- **Following a link**: Ctrl+click it in either mode, or just click it in live mode (where it
  shows rendered). A link to a note that isn't there yet makes it, beside the current note.
- **Backlinks**: Peek lists the notes linking to the open one, with the line each link is on,
  and the open note's own links (faint when there's no note yet; clicking makes it). Each shows
  only when there are some.
- **Renaming** a note (its title, or Rename) changes the `[[links]]` to it in every note, keeping
  their `|shown text` and `#heading`.

## Graph

Ctrl+G (or View → Graph, or Graph in Quick Actions) shows the vault as a graph in place of the
note: a dot for each note and a line between two notes when either links to the other, however often. A link to a heading or a block counts toward its note; a link to a note that
isn't there yet draws nothing. A note's dot grows a little with its links. Esc, the close button
or Ctrl+G again goes back to the note.

- **Moving around**: drag the background to pan, the wheel or a pinch to zoom, and drag a dot to
  move it: it stays where you drop it until you quit Rivet Notes, and only its neighbors ease after
  it. Until you pan, zoom or move a dot, the graph keeps itself framed as it settles; a
  double-click on the background frames it again.
- **Pointing** at a dot lights it, its lines and its neighbors, fades the rest, and names it.
  Zoomed in far enough, every dot is named.
- **Clicking** a dot opens its note. Ctrl+click opens it behind the graph: it becomes the open
  note (marked with a ring, as a selected bullet's node is), Peek shows it, and the graph stays.
  Clicking a tag shows its notes in the sidebar.
- **Vault or This Note**: the bar over the graph switches between the whole vault and the open
  note with the notes 1 link away, or 2 links away.
- **Find a note in the graph** lights the dots whose names have what you type.
- **What the graph shows** (the funnel button): Tags as Nodes (off at first; each tag is a square
  linked to its notes), Notes Without Links (on), Templates (off: the templates folder is left
  out), Daily Notes (on) and Color by Folder (off; each top folder takes a color from the
  desktop's palette in turn: the accent, its secondary and tertiary colors, then the accent's hue
  turned). These are kept, and follow you with settings sync.

Peek's **Graph** card shows the open note and its neighbors, 1 or 2 links away, drawn the same way, beside the note's backlinks and links. Pointing and clicking work as in the full graph, and its button opens the full graph.

The graph follows the vault as it changes: a note added, renamed, linked or deleted moves only its
own dot and lines (a new note starts beside the notes it links to; a renamed one keeps its
place), and the rest moves just enough for its neighbors to make room. The layout is a
force-directed simulation (links pull, dots push apart, Barnes-Hut so each step is about n log n)
run a step at a time, at most 4 ms of each frame; a vault of 2,000 notes settles in about 200
steps (`cargo test -p rivet-notes graph` prints the timings).

## Journal blocks

An alpha module, off by default: turn it on in Preferences → Modules. With it off, the same
lists are plain Markdown lists (Enter, Tab and Shift+Tab still work), with no folding, moving,
selecting or zooming, and a link to a bullet scrolls to it instead of zooming in. The file is the
same either way.

Most editors make you pick: long-form pages, or an outliner where everything is a bullet. Notes
lets one note be both. A journal block is a nested Markdown list sitting between paragraphs and
headings, so a day can open with a paragraph, log the morning as bullets, go back to prose for
the meeting that ran long, and start another block underneath. Have as many as you like in a
note.

- **Starting one**: `/journal` in the slash menu, Shift+Ctrl+J, or Format → Journal Block. On
  a line with text the block starts on a line of its own below, with a blank line between, so
  any Markdown app sees the paragraph and the list apart. Typing `- ` starts one too: any
  list is a journal block.
- **Outliner keys** on a bullet: Enter adds the next bullet (the first one under it when it has
  some showing), Tab and Shift+Tab move a bullet in and out a level with what's under it, and
  Shift+Ctrl+Up and Shift+Ctrl+Down (or Alt+Up and Alt+Down) move a bullet, with what's under
  it, past the bullet before or after it at the same level. Enter
  on an empty bullet comes out a level, and at the top level it leaves the block: the empty
  line becomes the blank line before your next paragraph.
- **Folding** (live mode): a bullet with bullets or blocks under it folds with Ctrl+Up and opens with
  Ctrl+Down, or with a click on the arrow left of it. A folded bullet wears a ring. The caret
  skips what's folded.
- **Nodes** (live mode): a bullet's dot is its node. Pointing at it draws a faint ring;
  clicking it selects the bullet: the ring goes solid and the bullet's line lights up. The
  caret stays where it was and the text lets go of the keyboard, so Up and Down select the
  bullet above or below (only bullets showing), and Esc lets go and puts the caret back. A click
  in the words lets go too. Right-click a dot (or press Shift+F10 or the Menu key with a bullet
  selected) for its menu: Zoom In, Fold or Unfold, Copy Bullet Link, Copy File Link, Move Up,
  Move Down, Indent, Outdent, Signifier, Migrate to Today and Delete. Delete takes the bullet
  with everything under it; Ctrl+Z puts it back. Todos and signifiers wear a box instead of a
  dot, so they're reached with the caret as before.
- **Guides** (live mode): while the caret, or the selected bullet, is in a bullet with others
  under it, faint lines run down from each bullet above it in that branch through what's under
  it, in the indent. Anywhere else, and outside journal blocks, the page stays clean.
- **Zooming** (live mode): Ctrl+click a bullet's dot, press Alt+Right on it, or right-click it for
  Zoom In, and the note shows only that bullet and what's under it, as WorkFlowy does. The
  bullet's words become the page's title (still editable), the bullets under it move out to the
  left edge, and the rest of the note, its title and its properties step aside. It's the same
  note and the same file: nothing is written to zoom. Any bullet can be zoomed into, even one
  with nothing under it yet; Enter at the end of the title starts the first bullet under it.
  Ctrl+A on the title selects the title; pressed again, everything in the zoom.
  The caret stays inside the zoom, and keys that would move the title or take a bullet out of
  the zoom (Tab and Shift+Tab on the title, Shift+Tab on a bullet at the zoom's top level)
  do nothing.
- **Getting out**: the breadcrumb over the zoom reads note › the bullets it's inside › this
  one, each bullet with its node in front. Click the note's name to see the whole note, a bullet to zoom out to it, or the × at the
  right. Esc and Alt+Left zoom out one level; Ctrl+Esc zooms all the way out (Shift+Esc too,
  for desktops that keep Ctrl+Esc for themselves). If the zoomed bullet is deleted (by an undo,
  or a change made elsewhere), Notes zooms out and says so.
- **Back and forward**: Ctrl+[ and Ctrl+] (or the mouse's side buttons) step back and forward
  through the notes and zooms the window has shown: opening a note, following a link and
  zooming in or out each count. Each place comes back scrolled where you left it. History lasts
  until Notes closes. Reading view shows the zoom
  too: the bullet as the title, and what's under it.
- **Signifiers**: rapid logging marks written as the alternate check boxes Obsidian's themes
  use, so the file stays plain Markdown. Right-click a bullet for Signifier to change one.

| Written | Means | Shows as | On the Todos page |
| --- | --- | --- | --- |
| `- [ ]` | Todo | an empty box | open |
| `- [/]` | Todo in progress | a half-filled box | open (In progress) |
| `- [x]` | Done | a ticked box | done |
| `- [>]` | Migrated: moved on to a later day | a box with ›, words faint | not listed |
| `- [<]` | Scheduled: put in the future log | a box with ‹, words faint | not listed |
| `- [-]` | Cancelled | a crossed box, words struck through | not listed |
| `- [o]` | Event | a circle | not a todo |
| `- ` (or `- [n]`) | Note | a bullet | not a todo |

  A migrated, scheduled or cancelled todo is closed where it is: it isn't open, because its
  work lives somewhere else now (or nowhere), and it isn't done either, so it leaves the Todos
  page, the counts in Peek and on Rivet Shell's panel. `[o]` is Notes' own choice for events
  (there's no common one); other apps show it as a list item starting with `[o]`.
- **Migrate to Today** (right-click an open todo, with the Daily notes module on) marks it
  `[>]` and adds the same todo, with its tags and details, to the end of today's daily note.

### Blocks inside a bullet

A bullet's words can be more than a line of text, as CommonMark list items can, and other
Markdown apps read them as a list item holding those blocks:

| Written | Shows as |
| --- | --- |
| `- ## Monday` | a heading, with its bullet |
| `- [ ] Call the bank` | a todo (or any signifier) |
| `- > Ship small, ship often.` | a quote |
| `- ![whiteboard](whiteboard.png)` | the picture, in line with the bullet's words |

Under its first line, indented to where its words start, a bullet can hold more lines of its
words, more paragraphs (after a blank line), a code block, a quote, a picture or a table:

````markdown
- Smoke test the build
  It needs a clean profile, so:

  ```sh
  cargo run --release
  ```
````

Live mode and the reading view draw each one as they would anywhere else, lined up with the
bullet's words, with the bullet beside the first line. In live mode, as outside a bullet, a
table shows as its Markdown; the reading view draws it as a table. Everything a bullet holds
goes with it: folding hides what's under its first paragraph, zooming in shows it, and Tab,
Shift+Tab and the move keys take it along. Enter on a line under a bullet starts the next line
in the same column (Enter on an empty one leaves the bullet). The slash menu on a bullet's
words offers what fits there: a heading, todo or quote changes the bullet itself, and
**Paragraph**, **Code block** and **Table** start one under it.

### Linking to a block

Two ways, and nothing on the page marks blocks until you link to one:

1. **From where the link goes:** type `[[`, the note's name, then `#`. Notes lists the note's
   headings. Type `^` (or some of the block's words) to list its bullets, paragraphs, quotes,
   code blocks and tables by their words; letters in order are enough, as in Quick Open. Up and
   Down choose, Enter or Tab links it. A block with no ID gets one in its note at that moment.
2. **From the block:** put the caret in it and press Shift+Ctrl+L (or right-click it for Copy
   Block Link, Copy Bullet Link or Copy Heading Link), then paste the link where it goes.

### Links to a block

Right-click any block for a link to it: **Copy Bullet Link** on a bullet, **Copy Block Link** on
a paragraph, quote, code block or table, and **Copy Heading Link** on a heading. The first time,
Notes gives the block an ID, the way Obsidian writes them, and nothing is added to blocks nobody
links to:

| Block | Where the ID goes |
| --- | --- |
| Bullet, todo, list item | The end of its line: `- [o] Standup at 10 ^k3x9qa` |
| Paragraph, quote | The end of its last line |
| Code block, table | A line of its own after it, set apart by a blank line: `^k3x9qa` |
| Heading | No ID: it's linked by its words, `[[2026-12-11#Standup]]` |

Live mode hides the IDs (an ID on a line of its own takes no room), and so do the reading view
and the pages of notes shared by link; other apps show a short token.

- The link is `[[2026-12-11#^k3x9qa]]`. Following a link to a bullet opens the note zoomed into
  the bullet (in live mode). Ctrl+click it instead for the whole note: Notes opens the bullets
  it's folded under, scrolls to it and lights it up for a moment. A link to any other block or
  a heading scrolls to it and lights it up.
- **Pointing at a link** to a block or heading shows where it is (the note, then the bullets it
  sits in) and its first lines.
- **A link whose block is gone** is drawn faintly with a dotted line under it, and pointing at
  it says so.
- **Renaming a heading** in Notes takes the links to it along: when the caret leaves the
  heading, links to it in every note of the vault use its new words, and Notes says how many
  changed. Undo there puts the heading and the links back.
- **Copy File Link** gives `file:///home/you/Notes/Journal/2026-12-11.md#^k3x9qa` for use
  outside Notes; `rivet-notes` opens it (or the path with `#^k3x9qa`) zoomed into that bullet,
  in the vault it belongs to.
- Renaming the note keeps links to its blocks, like its other links. A bullet, paragraph,
  quote, code block or table other notes link to shows how many beside it (a code block at its
  top, a table after its first row); pointing at the count lists them. Peek lists them under the
  block they point at, and a click on the block scrolls to it.
- **A block moved to another note** (cut and pasted, ID and all) is still found: links to it
  show where it is now and lead there, as long as only one note has that ID. The links aren't
  rewritten.
- Obsidian reads the same links and IDs. Logseq's `id::` and `collapsed::` lines are read too
  (a Logseq bullet marked collapsed starts folded) and never written.

### Where folds are kept

Folds are Notes' own, kept in `~/.local/state/rivet-notes/folds`, never in the note, so folding
changes nothing on disk. A fold is kept by the bullet's block ID when it has one, else by its
words, so it holds while the rest of the note changes; editing a folded bullet's own words
keeps its fold too. Renaming or moving a note keeps its folds.

## Quick Open and Quick Actions

Ctrl+P opens Quick Open: type part of a note's title or folder (letters in order are enough,
like `rvft` for Rivet FTP) and press Enter. With nothing typed it lists the most recently edited
notes. Shift+Ctrl+P opens Quick Actions: every command and option by name, with on / off options
ticked. Both are the same panel as Rivet Files' (shared in `rivet_look::quick`).

The status bar shows the vault (muted, with a vault icon) and the open note's words, plus any
problem (in red); View → Status Bar hides it.

## Modules

Optional features, turned on in Preferences → Modules: super todos, daily notes, and
[journal blocks](#journal-blocks) (alpha).

- **Daily notes**: a note for each day, named by its date (`2026-11-16.md`) in a folder you
  pick (Daily by default; it's made when first needed). Ctrl+D, File → Daily Note, or
  the + button (which then offers New Note or Daily Note) opens today's note, making it
  with a `daily` tag when it isn't there yet.

## Live mode

Two ways to edit, for every note at once, switched with the button left of the reading view's
eye in the note's breadcrumb line (or beside the title when breadcrumbs are off): a bolt in live
mode, brackets in source mode. Preferences → Editor, View → Live Mode and Quick Actions switch it
too, with or without a note open. The reading view (the eye, Ctrl+Space) works in either:

- **Source**: the Markdown as written, colored.
- **Live**: you still write Markdown, but every line except the one you're on shows rendered (the line you're on stays
  plain Markdown until you leave it; a heading takes its size as soon as its `#` marks are typed):
  the marks (`**`, `#`, backticks, link addresses…) fold away, headings show at their size, lists get bullets, todos get check boxes
  you can click to tick or untick (the cursor stays where it was), quotes get a bar, `---` becomes a rule, and code blocks are colored for their
  language with their fences tucked away until you move into the block. With the keyboard
  elsewhere, the whole note shows rendered.

## Super todos (module)

Turned on in Preferences → Modules, where the todo tags are set (`#task` by default). A plain
`- [ ]` stays an ordinary todo; one carrying a todo tag is a **super todo**, and Shift+Ctrl+T
makes the line at the cursor one (adding the tag, and the `- [ ]` if needed).

- Its details are plain text in the line: `- [ ] Send the invoice #task #work due:2026-12-01 priority:high`.
  Progress is the box: `[ ]` to do, `[/]` in progress, `[x]` done.
- In live mode the details don't show as text: the todo tag folds away, the due date becomes a
  pill (Today, Tomorrow, Friday, 3 days late… colored for how soon it is) and the priority a
  colored flag; an in-progress todo's box is half filled.
- In live mode, clicking a super todo's words opens its panel (the line stays rendered; *Edit
  text* in the panel puts the cursor at the end of the line, and *Plain todo* turns it back
  into an ordinary todo, dropping its todo tag, due date and priority).
- On a super todo's line (cursor or pointer) an arrow button also opens the panel for its progress (To do, In
  progress, Done), due date (Today, Tomorrow, Next week or a calendar), priority (flags) and tags.
- **Todos page** (the check box button at the top right, File → Todos, or Quick Actions): every
  super todo in the vault. Filter by text, Open / In progress / Done / All, when it's due (overdue, today, next
  7 days, no date) and tag; sort by due date, priority or note, which also groups the list (Overdue,
  Today, Next 7 days… or by priority or note). Tick a box to finish a todo (its
  note changes on disk); click a row to open its note. Overdue dates are red.
- The Todos page has two views (the List / Board switch at its top right, remembered): the
  list above, or a **board** with To do, In progress and Done columns of cards. Drag a card to
  another column to change its progress (its note's `[ ]`, `[/]` or `[x]` changes); click a card
  to open its note. Search, when and tag filters apply to both.
- Peek on the Todos page is its own: list or board, full width or centered (the page's own width,
  apart from the notes'), and counts of to do, in progress, done, overdue and due soon.

## Slash menu

Type `/` at the start of a line (or after a space) for a menu of blocks: headings 1–3, bulleted
and numbered lists, a todo, a super todo (with that module on), a quote, a code block, a
divider, a link to a note, or today's date, and a journal block. Keep typing to filter (`/h2`, `/code`); Up/Down
choose, Enter or Tab adds it, Esc hides the menu. Used mid-line, line blocks start a new line.
On a journal bullet's words the menu offers what a bullet can hold instead of lists: a heading,
todo or quote turns the bullet into one, and a paragraph, code block or table starts under it
(see Blocks inside a bullet).

## Attachments and pictures

Drop files from a file manager onto a note: they're copied into the vault's attachments folder
(`Attachments` by default; Preferences → Editor → Attachments), never overwriting (a second
`photo.png` becomes `photo 2.png`), and linked where the cursor is, relative to the note so any
Markdown app finds them: `![photo](../Attachments/photo.png)` for pictures, `[report](…)` for
other files. In live mode, a line that's only a picture shows the picture, fitted to the page;
the reading view shows them too.

## Moving lines

Point at a line and a handle (⠿) shows in the margin beside it; drag it up or down and drop it
where the marker shows. A list item or todo brings the items nested under it, and a fenced code
block moves as a whole. Works in both editing modes.

## Formatting

Keys that turn the selection (or the word under the cursor) into Markdown, and back again when
pressed a second time: Ctrl+B bold, Ctrl+I italic, Shift+Ctrl+X strikethrough, Ctrl+E inline
code, Ctrl+K link (a web address becomes the link's target), Ctrl+1/2/3 headings and Ctrl+0
plain text, Shift+Ctrl+8/7/9 bulleted, numbered and todo lists, Ctrl+Enter ticks a todo,
Shift+Ctrl+Q quote, Shift+Ctrl+E code block. They're also in the Format menu, the text's
right-click menu and Preferences → Keyboard. Selecting text brings up a small bar above it with
the common ones (bold, italic, strikethrough, code, link, headings, lists, quote).

## Reading view

Ctrl+Space (or View → Reading View, or the eye at the right end of the note's breadcrumb line) shows the open note as a
rendered page: headings, bold and italic, lists and todos, quotes, code blocks with colors and a
Copy button, tables, rules, links, `#tags` and pictures stored beside the note. Links to other
notes (`[[Name]]` or a relative `.md` path) open them in place, and Backspace goes back. Arrow
keys, Page Up/Down, Space, Home and End scroll. Esc or Ctrl+Space closes it.

## Peek

The right-sidebar button at the far right of the toolbar (or F11, or View → Peek) opens Peek, a panel on the
right about the open note: how it's shown (full width or a centered column, and whether the
properties sit above the text), the file (name, folder, size, words, characters, lines, reading
time), its dates (edited, created, saved) and its properties. Its Graph card shows the open note
and its neighbors (see Graph). A width chosen in Peek is that note's
own (it follows the note when it's renamed or moved; its Reset button drops it). Preferences →
Appearance → Default note width sets it for every other note.

## Zen mode

F12 (or View → Zen Mode, or Zen Mode in Quick Actions), the key Rivet Files uses for its own Zen
mode, leaves only the note: the sidebar, Peek, the toolbar, the menu bar, the status bar, the
breadcrumbs and the properties go, the window goes full screen (where the compositor allows it),
and the text sits in a centered column at the Centered width. Properties come back while one is
being added or renamed. Zoomed into a bullet, its breadcrumb stays, small and faint, as the way back
out. A problem that can't be saved shows over the bottom of the window, as it does without the
status bar.

Everything else works as usual: typing, journal blocks, zoom, the slash menu, Quick Open (Ctrl+P),
Quick Actions (Shift+Ctrl+P) and Preferences (Ctrl+,). Ctrl+F opens Quick Open, since the search
field is in the toolbar.

To leave, press F12 again, or Esc when nothing else wants it: zoomed in, Esc zooms out first, and
an open menu, panel, question or field being typed in takes Esc before Zen mode does. Moving the
pointer to the top edge brings down a slim bar with the note's title and **Leave Zen Mode**; it
shows for a moment on the way in too, then goes when the pointer leaves it. A window that was full
screen before stays full screen after.

Preferences → Editor → Zen mode → **Dim all but the paragraph you're writing** (off by default)
fades every paragraph but the caret's: a paragraph runs between blank lines, and each list item,
heading, quote and code fence starts one of its own.

Zen mode lasts until it's turned off or the window closes: Notes always starts with its bars.

## Colored headings

Preferences → Appearance → Headings → **Colored headings** (also in Quick Actions; off by
default) gives each heading level a color from the theme: H1 in the accent, H2 in the palette's
tertiary color and H3 in its secondary color, then H4 to H6 in the same three a step toward the
text color. When the desktop's palette has no secondary or tertiary color, or Notes uses an accent
of its own, those two are worked out from the accent, as Rivet's icons do. They change with the
desktop's colors like everything else. Each one is moved toward the text color until it reads at
WCAG AA (4.5 to 1) on the note's page and on the reading view's window, in dark and light, Modern
and Retro. Live mode and the reading view use them; source mode keeps its Markdown colors, and
pages shared through Burrow Bubble keep their own look.

## Fonts

Preferences → Editor sets three fonts, the editor's size and its line spacing: **Interface** (menus, sidebar;
like the desktop by default), **Editor** (the note's text; the interface font by default) and
**Monospace** (code blocks, `inline code` and other embedded text; the system's by default). A
sample shows the editor's fonts as you choose.

## Keys

| Key | |
| --- | --- |
| Ctrl+N / Shift+Ctrl+N | New note / new folder (in the current folder) |
| Ctrl+S | Save now |
| Ctrl+Space | Reading view (Esc closes it) |
| Ctrl+G | Graph of the vault (Esc closes it) |
| F11 | Peek |
| F12 | Zen mode: only the note, full screen (F12 or Esc leaves it) |
| Ctrl+F | Search |
| Ctrl+T | Switch folders / tags, or fold the tags pane when it's below |
| Ctrl+P | Quick Open: go to any note by typing part of its title or folder |
| Shift+Ctrl+P | Quick Actions: every command and option by name |
| Ctrl+D | Daily note (with the Daily notes module on) |
| Shift+Ctrl+J | Start a journal block at the cursor |
| Tab / Shift+Tab | On a bullet: in or out a level, with what's under it |
| Shift+Ctrl+Up / Shift+Ctrl+Down | On a bullet: move it, with what's under it, past the one before or after it (Alt+Up / Alt+Down too) |
| Ctrl+Up / Ctrl+Down | On a bullet: fold / open it (live mode) |
| Alt+Right / Alt+Left | Zoom into the bullet at the cursor / out one level (live mode) |
| Esc | Zoomed in: out one level |
| Ctrl+Esc (or Shift+Esc) | Zoomed in: all the way out |
| Ctrl+[ / Ctrl+] | Back / forward through the notes and zooms shown (the mouse's side buttons too) |
| Enter | On a bullet: the next bullet; on an empty one, out a level or out of the list |
| F9, Ctrl+M | Show or hide the sidebar, the menu bar |
| Ctrl+, | Preferences |

## Command line

```sh
rivet-notes ~/Documents/Notes     # open that folder as a vault
rivet-notes tags ~/Documents/Notes  # the tags in a vault, most used first
rivet-notes ~/Documents/Notes --note "Projects/Rivet FTP.md"   # open on that note
rivet-notes new --vault ~/Documents/Notes Shopping list        # make a note and open it
rivet-notes ~/Documents/Notes/Journal/2026-12-11.md#^k3x9qa    # open a note on a bullet
rivet-notes 'file:///home/you/Documents/Notes/Journal/2026-12-11.md#^k3x9qa'   # the same, as a file link
```

## On Rivet Shell's panel

With Rivet Shell, turn on the Notes plugin (Settings, Plugins), choose the vault there, and add
its item to a panel. Clicking the item lists the vault's open todos (the ones tagged as todos,
or every todo), most pressing first, and the latest notes; a click opens the note. A dot and a
number show when todos are due, with a notification once for what's due today. In the launcher,
type a title and choose New Note.

## Next

Links between notes (`[[Note]]`) and backlinks,
templates, and the full-text search in the shared file views.
