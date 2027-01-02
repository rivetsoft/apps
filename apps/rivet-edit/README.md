<img src="data/rivet-edit.svg" width="96" alt="Rivet Edit icon">

# Rivet Edit

Part of [Rivetsoft Apps](../../README.md).

> **Released.** Rivet Edit has stable releases; every version is on the
> [releases page](https://rivetsoft.org/releases/?app=edit).

<!-- copy:lead -->
**A dope code editor.** Open a folder or one file and start typing: VS Code's keys or Vim's, syntax colors, suggestions as you type, go to definition and a Git tab.
<!-- /copy:lead -->

It's made of the same parts as Rivetsoft's other apps: your desktop's colors, fonts and icons, the
same menus, Preferences and quick panel.

![Rivet Edit with a Rust project open](../../docs/screenshots/edit-editor-wide.png)

![The terminal panel under the editor](../../docs/screenshots/edit-terminal-wide.png)

## Features

- **Folders and files**: open a folder as the workspace (its files in a tree, skipping `.git`,
  `target` and `node_modules`), or single files, each in a tab.
- **Preview tabs**: a single click in the tree (or Go to File) opens a file as a preview, in
  italics, which the next preview replaces. Double-click or Ctrl+click it in the tree, double-click
  its tab, or edit it, and it stays.
- **Tree-sitter colors** for Rust, Python, JavaScript, TypeScript and TSX, JSON, shell, C, Go,
  HTML, CSS, TOML and YAML; other files get the colors Rivet Files' Peek uses. Colors follow your
  theme and accent.
- **Color themes** for the editor: One Dark and Light, Dracula, Monokai (and Pro), Solarized,
  Nord, Gruvbox, Catppuccin (Latte, Frappé, Macchiato, Mocha), Tokyo Night (and Day), GitHub
  (Light, Dark, Dimmed), Rosé Pine (Main, Moon, Dawn), Everforest, Ayu (Dark, Mirage, Light),
  Material, Palenight, Kanagawa, Night Owl, Light Owl, VS Code Dark and Light Modern, JetBrains
  Darcula, Xcode Light and Dark, and High Contrast Dark and Light. Quick Actions → *Color Theme…*
  previews each as you move through the list; Preferences → Editor has them too. Or follow the
  app's own colors (the default).
- **Go to File** (Ctrl+P): type a few letters of a file's name or path. **Quick Actions**
  (Ctrl+Shift+P): every command and option by name. **Go to Line** (Ctrl+G).
- Line numbers, the cursor's line and column, word wrap (Alt+Z), Tab puts in spaces, code size
  (Ctrl+= and Ctrl+-), line height, and your choice of monospace font.
- Saves safely (write, then rename), keeps a file's permissions, reloads files changed elsewhere,
  and asks before closing or quitting with changes.
- **Terminal** (Ctrl+`): a panel under the editor with as many terminals as you like, each
  starting in the folder you have open, in the editor's font and colors. It's the same terminal Rivet Terminal uses.
- **Git** (Ctrl+Shift+G):
  - A panel with conflicts, staged changes and changes not staged yet: stage, unstage or discard
    a file, or a whole section.
  - Commit with a message (Ctrl+Enter), amend the last commit, or undo it.
  - Switch or make branches from the panel or the status bar, and sync, fetch, pull, push or
    publish.
  - Changed files are colored in the tree.
  - The gutter marks what changed since staged. Click a mark to see the old lines, revert that
    change or stage just it.
  - It runs your `git`, so your config, hooks and credentials apply. The git work is the shared
    `rivet-git` crate.

<table>
  <tr>
    <td><img src="../../docs/screenshots/edit-go-to-file-wide.png" alt="Go to File"></td>
    <td><img src="../../docs/screenshots/edit-commands-wide.png" alt="Commands"></td>
  </tr>
  <tr>
    <td><img src="../../docs/screenshots/edit-light-wide.png" alt="The light theme"></td>
    <td><img src="../../docs/screenshots/edit-preferences-wide.png" alt="Preferences"></td>
  </tr>
</table>

## Keys

Every key below can be changed on the Keyboard page in Preferences (F1).

| Key | |
| --- | --- |
| Ctrl+P | Go to a file |
| Ctrl+Shift+P | Quick Actions |
| Ctrl+O | Open a folder (type a path; Enter goes into a folder) |
| Ctrl+N / Ctrl+S | New file / Save |
| Ctrl+Shift+S / Ctrl+Alt+S | Save as / Save all |
| Ctrl+Z / Ctrl+Shift+Z or Ctrl+Y | Undo / redo (a word of typing, or a command, at a time) |
| Ctrl+W / Ctrl+Shift+T | Close tab / reopen the last one closed |
| Ctrl+Tab or Ctrl+PgDn / Ctrl+Shift+Tab or Ctrl+PgUp | Next / previous tab |
| Alt+1 to Alt+9 | Go to that tab |
| Ctrl+G | Go to line |
| Ctrl+` / Ctrl+Shift+` | Show or hide the terminal / open another one |
| Ctrl+Shift+C / Ctrl+Shift+V | Copy / paste in the terminal |
| F9 / Alt+Z / Ctrl+M | Sidebar / word wrap / menu bar |
| Ctrl+= / Ctrl+- / Ctrl+0 | Bigger / smaller / usual code size |
| Ctrl+, / F1 or Ctrl+? | Preferences / its Keyboard page |
| Ctrl+Shift+N | A new window, for another workspace (File, Open in New Window, or a folder's right-click menu, opens one on a folder) |
| F12 or Ctrl+click, Shift+F12 | Go to Definition, Find References (a list when there are several) |
| Alt+Left / Alt+Right | Back / forward through the places you jumped from |
| Ctrl+Space | Suggestions (they also open as you type; Enter or Tab puts one in) |
| Ctrl+F / Ctrl+H | Find / replace in the file (Enter, F3: next; Shift+Enter, Shift+F3: previous) |
| Ctrl+Shift+F | Search (and replace) in every file of the folder |
| Ctrl+D | Select the word, then add the next place it appears (another cursor) |
| Ctrl+Shift+L | A cursor at every place it appears |
| Alt+click, Ctrl+Alt+Up/Down | Another cursor there, or on the line above/below; Esc: back to one |
| Alt+Up/Down, Shift+Alt+Up/Down | Move the lines, copy the lines |
| Ctrl+Shift+K, Ctrl+L | Delete the lines, select the line |
| Ctrl+/ , Ctrl+] / Ctrl+[ | Comment the lines out (or back in), indent / outdent |
| Ctrl+Enter / Ctrl+Shift+Enter | A new line below / above (in the Git panel's message, Ctrl+Enter commits) |
| Ctrl+Shift+G | The Git panel, ready to write a commit message |
| Alt+F5 / Shift+Alt+F5 | The next / previous change since staged |

### Vim keys

Switch them on in Preferences > Editor (or Vim Keys in Quick Actions). Normal, Insert, Visual
and Visual Line modes; counts; `d` `c` `y` `>` `<` with motions (`w b e 0 ^ $ gg G { } % f t ; ,`)
and text objects (`iw aw i" a" i( a( i{ a{ i[ a[`); `x X s S C D Y J r ~ p P`; `u` and Ctrl+R;
`.` to repeat; `/ ? n N * #` to search; `gd`, `gr` and `K` for definition, references and hover; and `:w :q :wq :x :qa :42 :s/old/new/g :%s/old/new/g`.
The status bar shows the mode and the `:` line. Copies go to the clipboard too.

## Build and run

```sh
cargo build --release -p rivet-edit
./target/release/rivet-edit [FOLDER] [FILE...]
utilities/rivet-dev install edit                      # into ~/.local/bin and the app launcher
./target/release/rivet-edit mcp                    # tools for AI assistants, no window
```

`rivet-edit mcp` is a tool server for AI assistants (MCP, over standard input and output): open a
text file, replace exact text in it, and save a whole file. An edit is saved as it's made. It
opens no window, so it works with no display. To open a file called `mcp`, use `rivet-edit ./mcp`.

`rivet-edit mcp --all` also offers the tools of your other Rivetsoft apps that have them. The AI
Tools page in Preferences has a switch for each tool and for Ask first, and it copies the lines your
AI app's settings need.

Screenshots come from a demo project: `utilities/rivet-dev edit-screenshots`. Changes are in the
[changelog](CHANGELOG.md).

## Credits

File and folder icons are from [Material Design Icons](https://pictogrammers.com/library/mdi/) by
Pictogrammers, used under the Apache License 2.0 (see `LICENSE-APACHE`). Their shapes live in
`crates/rivet-look/src/mdi.rs`; the colors are Rivetsoft's, a little closer to your accent.
