# Memory in the Rivet apps

`crates/rivet-mem` holds what every app does about memory. It's re-exported as `rivet_kit::mem`:

- `alloc::setup()`, first in `main`: the allocator's settings, and a thread that hands free
  memory back to the system when the app is quiet. Rivet Shell, Files and Terminal call it.
- `alloc::released(bytes)` and `alloc::trim_soon()`: after a big free (a closed pane, pictures a
  cache let go of), the free memory goes back to the system half a second later, off the
  thread that draws.
- `ByteCache`: a cache kept under a size in bytes, least recently used out first. Rivet Media's
  thumbnails use it (128 MB, textures made at the size they're shown).
- `shared_file(path)`: a file's bytes read once per process, so every egui context (Rivet Shell
  has one per surface and popup) shares one copy of each font, and fontconfig's answers are kept
  so a new context doesn't run `fc-match` again.
- `mapped_file(path)`: a file mapped once per process, for big files read a little at a time.
  `rivet_look::fonts` maps every font this user can't write (system fonts) and reads the rest
  with `shared_file`, since a mapped file rewritten in place would crash the app. See "CJK fonts"
  below.
- `Usage` (RSS, PSS, anonymous, swap of any process) and `heap()`: for checks, benchmarks and
  rivetfetch's `rivet-memory` module. `RIVET_MEM_LOG=1` prints both at every trim and every
  quiet check.

## The allocator

Rivet keeps glibc's malloc and sets two things:

- **A 4 MB trim threshold.** Free memory at the top of the heap goes back to the system once
  there's 4 MB of it, instead of only past glibc's moving threshold, which grows up to 32 MB.
- **A 4 MB mmap threshold.** Setting the trim threshold also fixes the mmap threshold, at glibc's
  128 KB unless it's set too. At 128 KB every buffer of a few hundred kilobytes is mapped and
  unmapped each time, which costs CPU. At 4 MB, a folder's list or a decoded picture comes from
  the heap, and a wallpaper or a screen-sized buffer goes back to the system as soon as it's
  freed.

The idle thread checks the free heap every 30 seconds and runs `malloc_trim` when 16 MB or more
is free.

`RIVET_MALLOC=default` skips all of this, to compare. `GLIBC_TUNABLES` and `MALLOC_*_` set in
the environment win over Rivet's settings.

### Why not mimalloc, and why not fewer arenas

On the same binaries (main at 2599554), each app ran a long scripted session under plain glibc,
tuned glibc and mimalloc (`LD_PRELOAD`). PSS was taken at the end of the session:

| App | glibc | glibc, 2 arenas + 4 MB trim | mimalloc |
| --- | ---: | ---: | ---: |
| Rivet Shell | 100 MB | 49 MB | 99 MB |
| Rivet Files | 208 MB | 176 MB | 288 MB |

mimalloc saved nothing in Shell and grew Files, so it isn't worth a C dependency. Capping the
arenas looked free until the CPU benchmark below: at 2 arenas, Files' parallel read of a
100,000-item folder took 22 s of CPU against 8.8 s, because its threads queue for the arena
locks. At 8 arenas it took 10.0 s, and at 16 it took 8.8 s. Once trims run, the arena cap saves
nothing more: Shell ended at 34 MB uncapped and 37 MB at 2 arenas. So Rivet leaves the arena
count alone.

## Before and after

Main at 2599554 against this branch. Release builds, each session in its own headless labwc
(pixman, so egui draws through llvmpipe and textures count as process memory). The scripts are in
`~/.capy/work/apps19/` on the machine they ran on (`soak.py`).

- **Rivet Shell**: two 1920×1080 outputs, 60 rounds of `msg wallpaper next` through a folder of
  3,000 1080p photos, each round opening and closing the launcher, quick settings, calendar,
  notifications, power, sound and weather popups.
- **Rivet Files**: icon view of the same 3,000 photos, 40 rounds of 12 Page Downs, End, Home,
  zoom in twice and out twice, and a trip to another folder and back. Then it leaves for a folder
  with no pictures.
- **Rivet Terminal**: 30 rounds of three windows one after another, each with a 50,000-line
  scrollback and closing when its command ends: `seq 1 300000`, 2 MB of base64, and 400 lines
  of colored text.

| | Before | After |
| --- | ---: | ---: |
| Shell PSS at start | 64 MB | 45 MB |
| Shell PSS after the session | 108 MB | 49 MB |
| Shell PSS idle 2 minutes later | 108 MB | 46 MB |
| Shell idle CPU | 2.2% | 2.2% |
| Files PSS after the session, folder left (two runs each) | 173, 183 MB | 128, 113 MB |
| Files PSS idle 2 minutes later | 205, 183 MB | 137, 113 MB |
| Files idle CPU | 0.23% | 0.23% |
| Terminal PSS after every window closed | 73 MB | 69 MB |
| Terminal anonymous memory after every window closed | 50 MB | 41 MB |
| Terminal idle CPU | 0% | 0% |

These sessions are timed, so how much work gets done in them depends on how busy the machine
is. CPU used during the session varied up to threefold between identical runs, and isn't
comparable. CPU was compared on fixed work instead, median of 5 runs:

| Fixed work | Before | After |
| --- | ---: | ---: |
| `rivet-files --bench` on a shuffled 100,000-item folder | 8.96 s | 9.00 s |
| `rivet-shell --screenshot` | 0.45 s | 0.42 s |
| `rivet-terminal --screenshot` | 0.34 s | 0.26 s |
| Thumbnails of 3,000 photos, 4 times through, at one zoom | 7.8 s | 3.6–4.5 s |
| The same, zooming to 192 px on every fifth page | 8.2 s | 9.2 s |

The thumbnail rows come from a harness that drives `rivet_media::thumbs::Thumbnailer` from a
headless egui context, frame by frame. At one zoom, every thumbnail stays in the budget, where
the old cache of 800 kept reloading. Changing the zoom constantly costs more, because a bigger
zoom remakes the visible thumbnails at the bigger size.

## CJK fonts

A Japanese or Chinese font is big: Fedora's `NotoSansCJK-VF.ttc` is 32 MB and its monospace
`NotoSansMonoCJK-VF.ttc` 31 MB, and in a Japanese or Chinese locale fontconfig answers
`sans-serif` and `monospace` with them. Read into memory, each cost a process its full size;
mapped, only the pages of the glyphs drawn count (about 3 to 4 MB of the file for a window of
Rivet Files), and those are shared with every other app drawing from the same file.

Rivet Files' `--screenshot` of a folder of Japanese file names, debug build, peak while it ran,
on FedoraLaptop (Fedora 44), three runs each:

| | PSS | Anonymous |
| --- | ---: | ---: |
| English (`en_US`) | 26–31 MB | 8–14 MB |
| Japanese (`ja_JP`), the monospace font read | 58–65 MB | 40–47 MB |
| Japanese, every font mapped | 27–28 MB | 8–14 MB |
| Simplified Chinese (`zh_CN`), every font mapped | 28–33 MB | 8–14 MB |

The read monospace font was Files' own (`load_mono`, for previews and terminal mode), which
`rivet_look::fonts::data` now loads. Drawing the glyphs costs little more: about 100 kana and kanji
at ten sizes grew egui's glyph atlas from 8192×32 to 8192×64 pixels, 1 to 2 MB. With no CJK font
installed (fontconfig limited to Noto Sans) Japanese was 24 MB PSS, with boxes for every kana.

## Document covers in Rivet Files

Rivet Files draws the first page of a PDF or a comic zip (`rivet_doc::cover`) in a copy of
itself started for that one file (`rivet-files --doc-cover PX FILE`), never in the window's
process. PDFium is loaded only there, and everything the page needed goes back to the system
when the copy ends. The pages it draws are thumbnails like any other: the shared cache on disk,
and `rivet_media::thumbs`' 128 MB `ByteCache` in memory.

- **Only the first page is read.** PDFium reads a PDF through a file reader, a part at a time,
  and a comic zip gives up one entry (at most 64 MB). A 300 MB PDF of 200 pages peaked at
  13.6 MB in the helper, the same as a 23 kB one.
- **Each helper is held to 1 GB of data** (`RLIMIT_DATA`) and ends itself after 20 seconds, even
  when Files has quit. Files stops waiting after 15 seconds and kills it.
- **At most three run at once.** Thumbnails, Peek and Preview take turns, so scrolling through a
  folder of PDFs can't start one helper for each. A helper takes about 35 ms for a simple page
  on the Latitude E7270 (debug build), so one per file costs less than keeping one running.

## On a real screen, December 2026

The numbers above come from headless sessions drawn in software, where textures count as the
process's own memory. These are from a Softcore session on a Latitude E7270's own screen
(1366×768, Intel HD 520, main at 16eeee0f, release builds), each app after about two minutes of
use: opened, left idle for a minute, then scrolled or typed in. How they were driven is in
[performance.md](performance.md).

| | RSS | PSS | Anonymous |
| --- | ---: | ---: | ---: |
| Softcore, six terminals open | 100 MB | 51 MB | 25 MB |
| Rivet Shell (a panel, the dock, two widgets, no wallpaper picture) | 44 MB | 35 MB | 10 MB |
| Rivet Files, a folder of 5,000 files with no pictures, scrolled end to end | 91 MB | 64 MB | 25 MB |
| Rivet Edit, a Rust file of 20,000 lines (800 kB), scrolled and typed in | 148 MB | 122 MB | 72 MB |
| Rivet Terminal, after 200,000 lines of output | 84 MB | 58 MB | 22 MB |
| Rivet Notes | 84 MB | 57 MB | 20 MB |
| Rivet Reader, a PDF scrolled through | 92 MB | 65 MB | 29 MB |
| Rivet Manager | 82 MB | 51 MB | 20 MB |

RSS counts every page the process has touched; PSS divides the pages it shares with other
programs (libraries, fonts, the graphics driver) among them, so it's the number that adds up
across a desktop.

Against the sessions above: Shell's 35 MB PSS is under the 45 to 49 MB measured there, with one
smaller screen and textures on the GPU. Files' 64 MB is about half its 113 to 137 MB, with no
thumbnails to keep. Terminal's 58 MB is under its 69 MB.

Edit stands out: 72 MB of its own for a file of 800 kB, three times what the other apps hold.
Where it goes hasn't been measured yet.

## Found on the way

- **A Terminal window covered by another doesn't close when its command ends.** The compositor
  sends a covered window no frames, so the window never sees that its program exited. It keeps
  its scrollback until it's shown again. The soak opens windows one at a time because of this.
  With three overlapping windows of 50,000 lines, one stays open, holding about 170 MB.
