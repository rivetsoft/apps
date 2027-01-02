# <img src="data/rivet-snip.svg" width="40" alt=""> Rivet Snip

<!-- copy:lead -->
**Point a big red arrow at the bug.** Clip a screenshot, then crop it and add arrows, boxes, text and numbered steps. Blur replaces what's under it with blocks of color in the saved picture, so nobody can lift it off.
<!-- /copy:lead -->

**Alpha**: its releases are pre-releases ([every version](https://rivetsoft.org/releases/?app=snip)).

![Rivet Snip with a marked-up screenshot](../../docs/screenshots/rivet-snip-wide.png)

- **Crop** to the part that matters. The rest of the picture is kept until you save, so Undo
  brings it back.
- **Point things out**: arrows, lines, boxes, ovals, a pen, a highlighter, text, and numbered
  circles that count up as you click.
- **Blur** what shouldn't be read. It is replaced with squares of averaged color in the saved
  picture, not covered by something that could be lifted off.
- **Move and change** a mark after drawing it: select it, drag it, pick another color or
  thickness, or remove it. Undo and Redo go through every change.
- **Copy or save.** Copy puts the finished picture on the clipboard as a PNG. Save writes a
  PNG file.

## Where the picture comes from

Rivet Snip doesn't need a particular compositor. A picture reaches it in one of these ways:

| How | What to run |
| --- | --- |
| A compositor that takes its own screenshots hands over the file | `rivet-snip FILE --replace` |
| The same, without a file | `… \| rivet-snip -` (a PNG on standard input) |
| It takes a picture of the screen itself | `rivet-snip capture` |
| From the clipboard | `rivet-snip --clipboard`, or Ctrl+V in the window |
| From a file manager | Open With on a PNG, JPEG or WebP picture, or drop one on the window |

`rivet-snip capture` uses `grim` on compositors that let programs read the screen (Sway,
Hyprland, niri, Softcore and others with wlr-screencopy), and asks the desktop for the picture
(xdg-desktop-portal) on GNOME, KDE and the rest. It opens with the Crop tool, since a picture
of the whole screen is usually wanted for one part of it. `--delay SECONDS` waits first, for a
menu that has to be open.

To bind it to a key on a compositor with no screenshot tool of its own, bind
`rivet-snip capture`.

## Recording the screen

File, **Record the Screen…**, the launcher entry's **Record the Screen** action, or
`rivet-snip record` asks what to record: the screen, a window or a region, with the
microphone, the computer's sound or both, as MP4 (H.264) or WebM. The video is saved in your
Videos folder, and a window then offers to open it, copy its path or trim its ends.

![Rivet Snip asking what to record and with which sound, beside a finished recording being trimmed](../../docs/screenshots/rivet-snip-record-wide.png)

While it records, a tray icon shows the time and stops it. Where no panel takes a tray icon, a
small window does (it is in the picture when you record the whole screen).

| To bind to a key | What it does |
| --- | --- |
| `rivet-snip record --screen` | Start recording the screen (`--window` or `--region` too) |
| `rivet-snip record --stop` | Stop and save |

Add `--microphone`, `--computer-sound` or `--webm` to the first.

Snip runs what is installed, and encodes on the graphics card (VA-API) where it can:

| For | Needs |
| --- | --- |
| Screen or window | xdg-desktop-portal's screen sharing and GStreamer with its PipeWire plugin, or gpu-screen-recorder |
| Screen or region where the compositor offers wlr-screencopy (Softcore, Sway, Hyprland, niri and the like) | wf-recorder, and slurp for a region |
| Region elsewhere | the portal and GStreamer, with a frame of the screen to drag on |
| Sound | PipeWire, and ffmpeg or GStreamer's audio encoders |
| Trimming | ffmpeg |

## AI tools

AI assistants can use Rivet Snip to take a screenshot, start and stop a screen recording, list the
ones you have, and open a picture for you to mark up. The command is `rivet-snip mcp`, a tool server
that speaks MCP over standard input and output. With Ask first on, which is the default, your AI app
asks you before everything but the list.

`rivet-snip mcp --all` also offers the tools of your other Rivetsoft apps that have them. The AI
Tools page in Preferences has a switch for each tool and for Ask first, and it copies the lines your
AI app's settings need.

## Where Save writes

- Opened with `--replace`: over the file it was given. This is for a compositor that has
  just saved the screenshot and wants the marked-up one in its place.
- Opened from a file without `--replace`: a new file beside it, `NAME marked.png`. The
  original is left as it was.
- With no file (a capture, the clipboard, standard input): `Screenshot from DATE TIME.png` in
  `Pictures/Screenshots`, or in the folder `save_dir` names in the settings file.

Save As and Open use the desktop's file picker (xdg-desktop-portal). Where that isn't running,
Save, dropping a picture on the window and pasting one all still work.

## Keys

| Keys | What |
| --- | --- |
| V / C | Select / Crop |
| A / L / R / O | Arrow / Line / Box / Oval |
| P / H | Pen / Highlighter |
| T / N / B | Text / Number / Blur |
| Shift while dragging | Keep a line at a multiple of 45°, or a box, oval or blur square |
| Enter / Shift+Enter | Finish the text / start a new line in it |
| Delete, Backspace | Remove the selected mark |
| Esc | Clear the selection, or stop a crop |
| Ctrl+Z / Ctrl+Shift+Z, Ctrl+Y | Undo / Redo |
| Ctrl+C / Ctrl+S / Ctrl+Shift+S | Copy / Save / Save As |
| Ctrl+O | Open another picture |
| Ctrl+scroll, Ctrl+0, Ctrl+1 | Zoom, fit the window, actual size |
| Scroll, or drag with the middle button | Move around a zoomed picture |
| Ctrl+V | Paste a picture |
| Ctrl+M / Ctrl+, | Show or hide the menu bar / Preferences |
| Ctrl+Shift+P | Quick Actions |
| F1, Ctrl+? | Keyboard shortcuts |
| Ctrl+Q, Ctrl+W | Close |

The tools' letters and the keys with Ctrl can be changed on the Keyboard page in Preferences.

## Settings

`~/.config/rivet-snip/settings`, as `key=value` lines: `theme`, `accent`,
`follow_desktop_colors` and `text_size` as in Rivetsoft's other apps, `save_dir` (a folder;
empty for Screenshots in your Pictures), and `close_after_copy` (also File, Close After Copying in the
window). The color and thickness last used are remembered there too.

## Build and run

```sh
cargo build --release -p rivet-snip
utilities/rivet-dev install snip                    # into ~/.local/bin and the app launcher
target/release/rivet-snip capture
```

Recording's choices are kept there as `record_target`, `record_microphone`,
`record_computer_sound` and `record_webm`.

`wl-clipboard` is used when it is installed, so the copied picture stays on the clipboard
after the window closes; without it the picture is offered by the window itself.
