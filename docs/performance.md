# Performance on a small laptop

How the desktop and the stable apps run on a Dell Latitude E7270 (i7-6600U, two cores and four
threads, Intel HD 520, 1366×768 at 60 Hz, CachyOS): what was measured, what was slow and is fixed,
and what is still worth a look. Memory has its own page, [memory.md](memory.md).

Measured in December 2026 on main at 16eeee0f, release builds (`cargo build --release`), in a
Softcore session of its own on a spare TTY with Rivet Shell's default panel, dock and widgets and
no wallpaper picture.

## How it was measured

- **Startup** is the time from starting the program to its first frame handed to the compositor
  (the first `wl_surface.commit` with a buffer, from `WAYLAND_DEBUG=client`), the median of 5
  starts with everything already in the page cache.
- **Idle** is 60 seconds with the window open and nothing touched: the process's CPU time
  (`/proc/PID/stat`), how often its threads woke (voluntary context switches in
  `/proc/PID/task/*/status`) and how many frames it drew.
- **Frames** are counted from the same commits: the time between them, and the process's CPU time
  divided by the frames it drew. Scrolling is a virtual pointer's wheel at 60 steps a second
  (`zwlr_virtual_pointer_v1`), turning around every two seconds; typing is `wtype` at 30
  characters a second.
- **The compositor** is Softcore's own CPU time and frame counter (`softcore msg -j outputs`), the
  page flips the kernel reports (the `drm_vblank_event_delivered` trace point) and
  `intel_gpu_top`'s render-engine busy share, which is the GPU time of the app and the compositor
  together.
- **The whole session** is the CPU time of the session's control group, so it counts the programs
  Rivet Shell starts as well as Shell and Softcore themselves.
- Hot spots were found with `perf record -g` on the process while the same script ran. None of
  the apps has Tracy or another profiler built in.

Other work was held off the machine during each run. Numbers differ by a few percent from run to
run; the differences called out below are well outside that.

The sample data: a folder of 5,000 files and 40 folders with no pictures (icon view, the
default), a Rust file of 20,000 lines (800 kB), and 200,000 lines of colored text (18.6 MB) for
the terminal.

## What was slow, and what changed

| | Before | After |
| --- | ---: | ---: |
| **Rivet Edit**, typing in the 20,000-line file: CPU per frame | 13.2 ms | 5.6 ms |
| the same: Edit's share of one core | 76% | 33% |
| Rivet Edit, scrolling that file: CPU per frame | 5.2 ms | 3.0 ms |
| the same: frames later than 25 ms, of 900 | 31 | 8 |
| Rivet Edit, idle with that file open (the caret blinks twice a second): CPU | 2.2% | 1.0% |
| Rivet Edit, opening that file: time to the first frame | 290 ms | 215 ms |
| **Rivet Files**, idle: wake-ups a second | 36.5 | 3.5 |
| the same: CPU | 0.27% | 0.12% |
| Rivet Files, scrolling 5,000 items: CPU per frame | 6.4 ms | 5.3 ms |
| **Rivet Shell**, idle: programs it starts a minute | about 62 | about 10 |
| the same: the whole session's CPU (Softcore, Shell and what Shell starts) | 3.4% | 2.7% |
| the same: Shell's wake-ups a second | 31 | 21 |

What was behind each:

- **Edit copied the whole text every frame.** The hover code (what the pointer rests on, for the
  language server and plugins) turned the file into a list of characters before it knew whether
  anything was asked: 3.4 MB allocated, filled and freed per frame in a file of 800 kB, even for
  a blink of the caret. It now looks at the one line it needs, when it needs it.
- **Edit worked out the folds after every key.** Each edit is parsed again on the tab's own
  thread, which is quick, and then the places the code folds were found by walking the whole
  tree, which took most of that thread's time: with the copy above gone, that thread was 70% of
  Edit's CPU while typing. The folds now wait until the typing has paused for 120 ms. They only show beside
  the text when the pointer is over the gutter, and folded code moves with every edit as before.
- **Files' clipboard thread woke every 30 ms** to look for a command from the window (copy,
  paste, drag). The window now wakes it when there is one.
- **Every icon was looked up by searching.** `rivet_look::icon::Icon::for_key` went through every
  icon and its names for each name asked about, and a file's icon asks about several
  names every frame it's drawn. In Files' icon view that search was 15% of the CPU time while
  scrolling. It's a table now, for every app.
- **Shell read the network, Bluetooth, VPNs and the power mode every 10 seconds**, each by
  starting a program (`nmcli` three times, `bluetoothctl`, `powerprofilesctl`), and asked the
  compositor and the sound server again every 10 seconds too, though both tell it of every
  change. On a quiet desktop those programs used more CPU than Shell itself. Shell now looks at a
  few files the kernel keeps (which network interfaces are up, the radios' switches, Bluetooth's
  connections, the power profile) every 10 seconds and starts the programs only when one of them
  changed, when one of its own switches was used, and once a minute. The compositor and the
  sound server are asked again once a minute.
- Shell's thread that watches the Caps Lock and Num Lock lights reads them four times a second,
  not eight.

## The numbers now

Startup, to the first frame:

| | |
| --- | ---: |
| Rivet Files, the folder of 5,000 | 215 ms |
| Rivet Edit, the 20,000-line file | 215 ms |
| Rivet Terminal | 148 ms |
| Rivet Notes | 165 ms |
| Rivet Reader, a PDF | 139 ms |
| Rivet Manager | 203 ms |

Idle for a minute:

| | CPU | Wake-ups a second | Frames |
| --- | ---: | ---: | --- |
| Softcore, six terminals open | 1.3% | 4 | 1.4 a second |
| Rivet Shell | 1.7% | 21 | about 1 a second (the System widget's processor reading) |
| Rivet Files | 0.12% | 3.5 | none |
| Rivet Edit | 1.0% | 35 | 2 a second (the caret) |
| Rivet Terminal | 0.03% | 5 | none |
| Rivet Notes | 0.02% | 3.4 | none |
| Rivet Reader | 0.02% | 4.5 | none |
| Rivet Manager | 0.17% | 6 | one every 2 seconds |

Frames, each window alone on the screen and as wide as it:

| | Frames a second | CPU per frame | Between frames: median, 95th, 99th percentile | Softcore's CPU |
| --- | ---: | ---: | --- | ---: |
| Files, scrolling 5,000 items | 59.3 | 5.3 ms | 16.6, 21.8, 32.0 ms | 29% |
| Edit, scrolling 20,000 lines | 60.0 | 3.0 ms | 16.9, 20.4, 25.0 ms | 33% |
| Edit, typing in them | 57.9 | 5.6 ms | 16.6, 21.5, 32.7 ms | 28% |
| Terminal, scrolling back through that output | 60.0 | 2.2 ms | 16.7, 20.1, 24.2 ms | 31% |
| Terminal, `cat` of the 200,000 lines | done in 0.6 s | 3.6 ms | | 34% |
| Reader, scrolling a PDF | 59.8 | 3.0 ms | 16.8, 21.3, 25.4 ms | 34% |

Softcore with six terminals open, moving the focus a column at a time and opening and closing
the overview: every frame of the animations came 16.7 ms after the last (the median; the gaps
longer than that are the pauses between one animation and the next), with Softcore at 32% of a
core for the columns and 20% for the overview.

GPU time: with a window drawing at 60 frames a second the render engine was busy about 30% of
the time, 5 ms a frame for the app and Softcore together. Softcore's own share, drawing the
columns as they slide, was 4.3 ms a frame, and 4.8 ms for the overview.

## Still worth a look

- **Softcore takes about 5 ms of CPU for each frame a window draws**, 28 to 34% of a core at 60
  frames a second, which is more than any of the apps it's showing. The profile is flat: a third
  in the kernel's system-call path and DRM, a tenth in i915, a fifth in Mesa, and no function of
  Softcore's or Smithay's above 1%. Fewer system calls a frame is the place to look.
- **Rivet Shell draws the whole desktop surface again when a widget's number changes**, about
  once a second with the System widget: 10 ms each time on a screen with no wallpaper picture,
  of which 3 ms is the drawing. It's most of Shell's 1.7% at idle. Drawing only the part that
  changed, as the panels do, needs the last frame kept for the desktop surface too.
- **Files' late frames while scrolling.** About 4 to 6% of its frames come more than 25 ms after the
  last, before and after these changes, though the CPU time per frame is well under a frame.
- **Edit's memory.** 148 MB with the 800 kB file open, the most of any app here
  ([memory.md](memory.md)).
- **Edit sends the whole text to its tree thread on every edit**, a copy of the file per key.
- **Softcore reads its settings and the desktop's colors again for every file event in the
  folders it watches**, a few milliseconds a time. A program that writes there many times a second (a
  log kept beside `settings`, for one) doubles Softcore's CPU while it does.
- **Rivet Manager draws a frame every 2 seconds** with nothing changing.

## Measuring again

`RIVET_FRAME_STATS=1 rivet-files --screenshot out.png` prints Files' own frame times,
`RIVET_SHELL_TIMING=1 rivet-shell` prints what each of Shell's frames cost and how much of the
surface it sent, `utilities/rivet-dev edit-bench` times Edit's frames on a big file with no
window (`RIVET_EDIT_BENCH_LINES=20000` for this size), and `rivet-files --bench FOLDER` times
reading a folder. For the rest, start the app with `WAYLAND_DEBUG=client` and count its
commits against `/proc/PID/stat`, as above.
