# Rivet Gauge and rivet-meter

Rivet Gauge (`apps/rivet-gauge`) is the system monitor and process manager. What it reads lives in
`crates/rivet-meter`, a crate with no interface, so Rivet Shell's system item, its System widget and
the HUD show the same numbers as the app, and a terminal front end can come later without
changing the crate. Early alpha and held back from release (`HOLD=1`).

## The pages

- **Processes**: this user's processes (or every user's), as a list or a tree (each under the one
  that started it), sorted by name, CPU, memory, disk traffic, PID or user, and searched by name,
  command, app or PID. On the chosen one: End Process (SIGTERM), Force Quit (SIGKILL), End Process
  Tree (SIGTERM to it and everything under it, the deepest first), Pause and Continue, Priority
  (Very High -10, High -5, Normal 0, Low 5, Very Low 10) and Properties, a window with its command,
  app (from its control group; Flatpaks by their id), IDs, owner, state, CPU, memory, disk traffic,
  threads, niceness, how long it has run and what it has open (files, pipes, and sockets named
  from /proc/net). Ending asks first unless Preferences says not to.
- **Resources**: the processor (whole, each core with its clock, the load), memory and swap, disk
  activity and the network (all together, and each disk and interface when there are several),
  the first graphics card, temperatures and fans, and the battery. Each graph is the last minute
  of readings.
- **File Systems**: each mounted disk once (btrfs subvolumes and loop devices left out), with its
  free space.
- **Startup Apps**: the XDG autostart entries, the person's own (`~/.config/autostart`) over the
  system's (`/etc/xdg/autostart`). Turning one off writes the person's copy with `Hidden=true`;
  turning it on writes `Hidden=false`, so a system entry is never touched.

`rivet-gauge mcp` serves `usage` and `processes` (they read) and `end_process` (it destroys, so
the person's AI Tools switches ask first by default).

## rivet-meter

| Piece | What it does |
| --- | --- |
| `Meter::read(Want)` | One `Reading`, its rates against the last: CPU and each core, clocks, load, memory, disks and interfaces, the battery; with `Want` the processes, file systems, sensors and graphics cards |
| `Watch` | A thread that reads at a chosen rate, keeps the latest `Arc<Reading>` and calls a waker; `set_want` and `refresh` read again at once |
| `History` | The last few values of one number, for a graph |
| `tree` | The order and depth to show processes as a tree, keeping each level's order |
| `send`, `kill_tree`, `renice` | Signals and priority; pid 0 and 1 are always refused |
| `open_files` | What a process has open, sockets named |
| `Cpu`, `memory`, `battery` | The one-number readings the Shell's panel takes |

Linux reads /proc and /sys. A process's name, command, owner and app are read once while it runs;
temperatures are read every 10 seconds at most, since an NVMe disk takes about 20 ms to answer;
nvidia-smi runs only when it's installed and graphics are asked for. On FreeBSD the processor,
memory, uptime and the process list come from `rivet_xdg::system`, the battery from ACPI's
sysctls (`hw.acpi.battery`), and the rest is empty, so
readouts hide themselves; CI lints that half (`freebsd-check` in ci.yml).

### What it costs

Measured with `cargo run --release -p rivet-meter --example read` on a 16-thread Ryzen with
about 145 processes, while two other builds ran:

| A reading | Processor time |
| --- | --- |
| CPU, cores, memory, disks, network, battery | about 0.5 ms |
| and the processes | about 7.5 ms |
| and file systems, sensors (cached) and graphics | about 8.5 ms |

Gauge reads every 2 seconds by default, and only what the page showing needs: the processes on
Processes (and while Properties is open), sensors and graphics on Resources, file systems on File
Systems. The window draws a frame when a reading arrives and when it's used, not continuously.

Gauge itself, measured: the release build set to read every second, left on each page for 60
seconds in a headless Softcore (`softcore --headless --greeter rivet-gauge`), its processor time
taken from `/proc/PID/stat`. Frames there are drawn by Mesa in software, so on a desktop whose
graphics card draws them it costs less.

| Page | Processor, share of one core | Memory (RSS) |
| --- | --- | --- |
| Processes | 1.9% | about 103 MB |
| Resources | 2.3% | about 104 MB |
| File Systems | 2.4% | about 105 MB |
| Startup Apps | 2.3% | about 105 MB |

Most of that is drawing a frame each second; the readings are about 0.75% of a core on
Processes and 0.05% on the others. At the default of 2 seconds, measured the same way, it was
1.1% on Processes and 0.8% on Resources.

## A terminal front end, later

Nothing in rivet-meter knows about egui: a `Reading` is plain data, `Watch` takes any waker, and
the actions return `io::Result`. A ratatui front end, like rivetctl's, would be
`rivet-gauge --tui` (one program, its window code left unloaded) or a separate `gaugectl`
beside `rivetctl`, either way built on the crate as it is. It isn't built yet.

## What's missing

- GPU names are the vendor's only for AMD and Intel ("AMD graphics"); Intel's busy share isn't
  read (i915 doesn't give one cheaply).
- No per-process GPU or network use.
- Raising a priority above Normal needs an administrator, which Gauge doesn't ask for.
- Battery: the kernel's numbers. The Shell still asks UPower first (for time left, health and
  connected devices) and uses rivet-meter's when UPower isn't there.
