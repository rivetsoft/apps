# gaugectl

<!-- copy:lead -->
**See what's eating your server.** Every process with its share of the processor, memory and disk, live graphs for the rest, and End Process for the one that won't quit, in any terminal, over SSH included.
<!-- /copy:lead -->

Rivet Gauge for the terminal. **Early alpha**, held back from release: build it from source with
`cargo build --release -p gaugectl`. It has no settings file yet, a process's Properties (its
open files and sockets) and Startup Apps are only in Rivet Gauge's window, and each disk and
network interface isn't graphed on its own.

![gaugectl's Processes page in Rivet Terminal, sorted by CPU](../../docs/screenshots/gaugectl-wide.png)

It reads through `crates/rivet-meter`, as Rivet Gauge and Rivet Shell's panel do, so all three
show the same numbers. It links no window code, so it runs on a server and over SSH.

## Using it

```sh
gaugectl                 # Processes, Resources and File Systems, full screen
gaugectl --every 5       # read again every 5 seconds (2 when not given; 1 to 60)
gaugectl --no-mouse      # leave the mouse to the terminal, to select and copy text
```

| Key | What it does |
| --- | --- |
| `1`, `2`, `3` or `Tab` | Processes, Resources, File Systems |
| `Up`, `Down`, `Page Up`, `Page Down`, `Home`, `End` | Pick a process (`k` and `j` too) |
| `/` | Find a process by name, command, app, user or PID: type, then `Enter` keeps it and `Esc` clears it |
| `s`, `Left`, `Right` | Sort by the next column; `S` turns the order around |
| `t` | Show each process under the one that started it |
| `a` | Every user's processes, or only yours |
| `e` | End Process: it's asked to close |
| `f` | Force Quit: it ends at once |
| `E` | End Process Tree: it and every process it started |
| `p` | Pause, or Continue |
| `n` | Priority: Very High, High, Normal, Low, Very Low |
| `m` or `Enter` | The menu of all of those |
| `R` or `F5` | Read again now |
| `?` | The keys |
| `q` | Quit |

End, Force Quit, End Process Tree and Pause ask first, and Priority is set from a list.
Raising a priority above where it is can take an administrator, which gaugectl doesn't ask for.

The mouse does the same: click a page, a column heading to sort by it (again to turn the order
around), a process, or a key along the bottom; right-click a process for its menu; scroll with
the wheel. While gaugectl has the mouse, most terminals select text with Shift held.

![gaugectl's Resources page: the processor and each core, memory, swap, disks, network and graphics](../../docs/screenshots/gaugectl-resources-wide.png)

## Colors

gaugectl uses the terminal's own colors, the same few rivetctl does. With `NO_COLOR` set it
uses none: the chosen row is reversed and the keys are bold, so nothing is told by color alone.

## FreeBSD

It runs where `rivet-meter` reads. On FreeBSD that is the processor, memory, uptime, the battery
and the processes by name and PID, so Processes shows those two columns, Resources the processor
and memory, and File Systems says it can't be read there. Ending, pausing and reprioritizing
work the same.
