# Changelog

## Unreleased

- First version: Rivet Gauge for the terminal. Processes as a list or a tree, to sort, find by typing, end, force quit, pause and reprioritize, each asked about first; Resources with graphs of the processor and each core, memory and swap, disks, the network and graphics, plus temperatures; and File Systems.
- The mouse works too: click a page, a column to sort by, a process or a key along the bottom, right-click a process for its menu, and scroll with the wheel. `--no-mouse` leaves the mouse to the terminal.
- Colors are left out when `NO_COLOR` is set, and the chosen row is shown reversed.
- Runs on FreeBSD with what FreeBSD reads: the processor, memory and the processes by name.
