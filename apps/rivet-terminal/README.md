# <img src="data/rivet-terminal.svg" width="40" alt=""> Rivet Terminal

<!-- copy:lead -->
**Panefully easy. Terminally addicting.** Tabs and split panes in six layouts. Drag a pane or a tab to another window and what's running keeps running. In your desktop's colors, or any of Rivet Edit's themes.
<!-- /copy:lead -->

**Released** ([every version](https://rivetsoft.org/releases/?app=terminal)).

![Rivet Terminal showing a picture of hills at sunset with kitten icat, under the command that drew it](../../docs/screenshots/rivet-terminal-images-wide.png)

![Rivet Terminal with three panes](../../docs/screenshots/rivet-terminal-wide.png)

- **Tabs and panes.** Each tab holds one or more panes, arranged by a layout: Tall (one on the
  left, the rest stacked on the right), Fat, Grid, Side by Side, Stacked, or One at a Time.
  New tabs and panes start in the folder you're in.
- **Moving between windows.** Drag a pane by the bar at its top onto another pane to swap
  them, or out of the window to move it to another window or into one of its own. A tab pulled
  down out of the strip moves the same way, and Detach Pane, Move Pane To and the tab's
  right-click menu do it from the menus. The programs keep running as they move.
- **Your colors.** It follows your desktop's colors (matugen / GTK) and accent, light or dark,
  as Rivetsoft's other apps do, with Rivetsoft's sixteen terminal colors leaning toward your accent.
  Or pick any of Rivet Edit's 40 color themes (One Dark, Dracula, Catppuccin, Gruvbox, Tokyo
  Night…); Color Theme in the command list shows each as you move through.
- **A real terminal.** 24-bit color, the alternate screen (vim, htop, less), mouse reporting,
  bracketed paste, wide characters, titles set by programs, and a large scrollback with search.
- **Pictures.** Programs that use kitty's graphics protocol show real images: `kitten icat`,
  chafa and timg (`-f kitty`, `-pk`), yazi's previews, and apps built on ratatui-image. Pictures
  scroll with the text and go when the screen is cleared. Sixel and iTerm2 pictures aren't
  supported yet.
- **The quick panel.** Ctrl+Shift+P runs any command, like Rivetsoft's other apps.

## Keys

Rivet Terminal's own keys use Ctrl+Shift, so plain Ctrl+letters reach your programs (Ctrl+C
stops one, Ctrl+D ends the shell).

| Keys | What |
| --- | --- |
| Ctrl+Shift+T / Ctrl+Shift+Q | New tab / close the tab |
| Ctrl+Shift+Enter / Ctrl+Shift+W | New pane / close the pane |
| Ctrl+Shift+N | New window |
| Ctrl+Shift+Right / Left, Ctrl+Tab | Next / previous tab |
| Ctrl+Shift+. / Ctrl+Shift+, | Move the tab |
| Ctrl+Alt+Shift+. / Ctrl+Alt+Shift+, | Move the pane |
| Ctrl+Shift+] / Ctrl+Shift+[ | Next / previous pane |
| Ctrl+Shift+L, Ctrl+Shift+Z | Next layout, one pane at a time |
| Ctrl+Shift+C / Ctrl+Shift+V | Copy / paste |
| Ctrl+Shift+F, Ctrl+Shift+K | Find in the scrollback, clear it |
| Shift+Page Up / Down, Ctrl+Shift+Home / End | Scroll |
| Ctrl+Shift+= / - / Backspace | Bigger / smaller / usual text |
| Ctrl+click | Open a link |
| Ctrl+Shift+P, Ctrl+, | All commands, Preferences |

## Build and run

```sh
cargo build --release -p rivet-terminal
./target/release/rivet-terminal                      # your shell
./target/release/rivet-terminal -d ~/projects        # starting there
./target/release/rivet-terminal -e htop              # a program instead of the shell
utilities/rivet-dev install terminal                 # into ~/.local/bin and the app launcher
```

The terminal itself is `crates/rivet-term` (a session in a pseudo-terminal, and an egui widget
that draws it), so Rivet Edit can have a terminal panel with the same code.

## AI tools

AI assistants can use Rivet Terminal to list the terminals you have open, read what one shows, and
run a command in a new tab where you can watch it. The command is `rivet-terminal mcp`, a tool
server that speaks MCP over standard input and output. With Ask first on, which is the default, your
AI app asks you before it reads a terminal, which can show passwords and keys. Running a command
always asks.

`rivet-terminal mcp --all` also offers the tools of your other Rivetsoft apps that have them. The AI
Tools page in Preferences has a switch for each tool and for Ask first, and it copies the lines your
AI app's settings need.

## Credits

Terminal emulation by [alacritty_terminal](https://github.com/alacritty/alacritty) (Apache
License 2.0). Pictures follow kitty's
[graphics protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/). Tabs, panes, layouts and the Ctrl+Shift keys follow
[kitty](https://github.com/kovidgoyal/kitty)'s lead.
