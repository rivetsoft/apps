# Rivet Cinema

<!-- copy:lead -->
**Watch movies and play music you legally own…** A queue of files, folders and playlists, a preview as you move along the seek bar, audio tracks and subtitles, and each file starts where you left it.
<!-- /copy:lead -->

**Alpha**: its releases are pre-releases
([every version](https://rivetsoft.org/releases/?app=cinema)). Not there yet: streams and web
addresses, and a queue kept between runs. Install it with Rivet Manager or rivet-tui, or [download it](https://rivetsoft.org/cinema/). However you install it, it plays
through your system's libmpv, below.

![Rivet Cinema showing a video with its controls, the seek bar and the subtitles menu](../../docs/screenshots/rivet-cinema-wide.png)

![Rivet Cinema with a music file: its cover, title and the queue](../../docs/screenshots/rivet-cinema-music-wide.png)

![Rivet Cinema in the Retro style, with its queue open beside the video](../../docs/screenshots/rivet-cinema-retro-wide.png)

![Rivet Cinema in the Retro style, playing music](../../docs/screenshots/rivet-cinema-music-retro-wide.png)

```sh
cargo build -p rivet-cinema
target/debug/rivet-cinema ~/Videos/film.mkv
target/debug/rivet-cinema ~/Music/Album        # a folder plays everything in it
utilities/rivet-dev install cinema                  # into ~/.local/bin and the app launcher
```

Rivet Cinema plays through **libmpv**, the library behind the mpv player, which it loads when
it starts. Install it with the system's packages:

| System | Package |
| --- | --- |
| Fedora | `mpv-libs` |
| Debian, Ubuntu 24.04 and later | `libmpv2` |
| Ubuntu 22.04, Linux Mint 21 | `libmpv1` |
| Arch | `mpv` (Rivetsoft's Arch package brings it) |

On Fedora the `mpv` player package doesn't bring `mpv-libs` with it, so install `mpv-libs` even
when mpv is there. Without it the window still opens and says what to install, and the Doctor in
Rivet Manager and rivet-tui gives the command for your system. The seek bar's frames come from
`ffmpeg` when it is installed.

## What it does

- **Plays** what mpv plays: nearly every video and audio format, with hardware decoding
  (VA-API) where the graphics card has it.
- **The queue** takes files, folders (everything in them, by name, then each folder inside)
  and `.m3u` or `.pls` playlists. Drag to reorder, double-click to play, repeat and shuffle.
  Opening more files while Rivet Cinema runs adds them to its queue.
- **The seek bar** shows a frame from where the pointer is, and marks chapters.
- **Audio and subtitle tracks** from menus. **Add Subtitle File…** loads one, and a subtitle
  file named like the video (`film.srt`, `film.en.srt`) loads by itself.
- **Resume**: a file over a minute long starts where it was left. Press Home to start over.
- **Music** gets its cover (from the file, or a `cover.jpg` beside it), title, artist and album,
  and a smaller window.
- **Full Screen** hides the controls and the pointer after two seconds of playing.
- **Keep on Top** shows the video in a small window of its own (see below).
- **MPRIS**: media keys, Rivet Shell's player controls and `playerctl` see and control it
  (`playerctl -p rivet_cinema status`).
- **The screen stays awake** while a video plays, by asking the desktop (its portal). Music
  doesn't keep it awake.

## Keys

| Key | Does |
| --- | --- |
| Space, K | Play or pause |
| Left, Right | Back or forward 5 seconds (Shift: 1, Ctrl: 30) |
| J, L | Back or forward 10 seconds |
| Up, Down, scroll on the picture | Volume |
| M | Mute |
| F, F11, double-click | Full Screen |
| Escape | Leave full screen |
| [ ] Backspace | Slower, faster, normal speed |
| N, P (Page Down, Page Up) | Next, previous |
| , . | A frame back or forward |
| 0 to 9 | Jump to 0% to 90% |
| Home | Start over |
| A, S | Next audio track, next subtitles |
| Z, X | Subtitles earlier, later |
| Q | Show the queue |
| T | Keep on top |
| I | Details of the file |
| Ctrl+O, Ctrl+Shift+O | Open a file, open a folder |
| Ctrl+, | Preferences |
| Ctrl+W, Ctrl+Q | Close the window, quit |
| Ctrl+Shift+P | Quick Actions |
| F1, Ctrl+? | Keyboard Shortcuts |

Any key above but 0 to 9 and Escape can be changed on the Keyboard page in Preferences.

## Keep on top

On X11 the small window asks to stay above the others. Wayland has no way for a window to ask
that, so the small window has an app id of its own, `rivet-cinema-pip`, for a rule in the
compositor:

| Compositor | Rule |
| --- | --- |
| Softcore | `rule.pip=app-id=rivet-cinema-pip floating` |
| Hyprland 0.55 and later, with a Lua config | In `hyprland.lua`: `hl.window_rule({ match = { class = "^(rivet-cinema-pip)$" }, float = true, pin = true })` |
| Hyprland 0.53 and later, with `hyprland.conf` | In `hyprland.conf`: `windowrule = match:class ^(rivet-cinema-pip)$, float on, pin on` |
| niri | `window-rule { match app-id="^rivet-cinema-pip$"; open-floating true; }` |
| Sway | `for_window [app_id="rivet-cinema-pip"] floating enable, sticky enable` |

Softcore draws floating windows over the columns of their workspace; it doesn't keep one on
every workspace yet.

## AI tools

AI assistants can use Rivet Cinema to see what is playing and what is in the queue, play files or
add them to the queue, and pause, skip or seek. The command is `rivet-cinema mcp`, a tool server
that speaks MCP over standard input and output. With Ask first on, which is the default, your AI app
asks you before it plays, queues or controls anything.

`rivet-cinema mcp --all` also offers the tools of your other Rivetsoft apps that have them. The AI
Tools page in Preferences has a switch for each tool and for Ask first, and it copies the lines your
AI app's settings need.

## Files

- `~/.config/rivet-cinema/settings`: volume, resume, hardware decoding, languages, subtitle size,
  repeat and shuffle, as `key=value` lines.
- `~/.local/state/rivet-cinema/positions`: where each file was left (a key for the file, not its
  name), the newest 500.
- `~/.cache/rivet-cinema/art/`: covers taken out of music files, for the desktop's player
  controls.

## License and libmpv

Rivet Cinema is MIT OR Apache-2.0, like the rest of the workspace, and so is everything it is
built from. How it uses libmpv keeps it that way:

- **Nothing of mpv is in the source.** The calls into libmpv are declared in our own code
  (`crates/rivet-media/src/mpv.rs`), written from mpv's documented C API. mpv's API headers
  are under the ISC license so that programs under any license can use them, and no mpv code
  is copied.
- **Nothing is linked when building.** The program opens `libmpv.so.2` (or `.so.1`) with
  `dlopen` when it starts. Building needs no mpv headers or libraries.
- **Nothing of mpv is shipped.** The source tarball and the AppImage contain no part of mpv
  or FFmpeg; libmpv comes from the system's own packages.
- **The person who installs libmpv combines the two**, on their own computer. Distributions
  build libmpv under the GPL (version 2 or later); the GPL is about passing software on, not
  running it, and the MIT choice of Rivetsoft's license is compatible with the GPL, so even a
  distribution that packages Rivet Cinema with libmpv can do so under the GPL's terms.
- **The other libraries are permissive**: egui and eframe (MIT or Apache-2.0), zbus (MIT),
  libc (MIT or Apache-2.0), raw-window-handle (MIT, Apache-2.0 or Zlib). The Rust crates that
  wrap libmpv (`libmpv2`, `libmpv-sys`) are LGPL, so they aren't used.

## Screenshots

`utilities/lib/cinema-samples.sh` makes sample media from ffmpeg's built-in test sources (a
fractal zoom, cellular patterns, tones) with made-up titles and covers it draws itself.
`RIVET_CINEMA_SCENE` picks what a `--screenshot` shows: `video`, `seek`, `queue`, `audio`,
`prefs`, `empty` or `missing`; `RIVET_CINEMA_SAMPLE` is the samples folder.

## Not yet

Streams and web addresses, a saved queue between runs, an equalizer, and chapters in a
menu of their own.
