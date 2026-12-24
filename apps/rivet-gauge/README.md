# Rivet Gauge

<!-- copy:lead -->
**See what's eating your computer.** Every process with its share of the processor, memory and disk, a minute of graphs for the rest, and End Process for the one that won't quit.
<!-- /copy:lead -->

Early alpha: not released yet, built from source.

![Rivet Gauge](../../docs/screenshots/rivet-gauge-wide.png)

## What's there

- **Processes**: yours or every user's, as a list or a tree, sorted and searched. End, Force Quit,
  End Process Tree, Pause, Continue, Priority and Properties (with the files and sockets a
  process has open).
- **Resources**: the processor and each core, memory and swap, disks, network and graphics over
  the last minute, with temperatures, fans and the battery.
- **File Systems**: each disk's free space.
- **Startup Apps**: what starts when you log in, each with a switch.
- Rivet Shell's processor and memory item, and its System widget, open it when it's installed.
- `rivet-gauge mcp`: tools for AI assistants that list processes and usage, and can end a
  process after asking.

Its readings come from `crates/rivet-meter`, which the Shell reads too. What's rough or missing,
and what it costs to run, is in [docs/gauge.md](../../docs/gauge.md).

## Build and run

```sh
cargo run -p rivet-gauge
target/debug/rivet-gauge --screenshot out.png    # the window with sample data, drawn in memory
```

Its settings are in `~/.config/rivet-gauge/settings`.
