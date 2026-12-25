//! gaugectl: Rivet Gauge for the terminal. Processes to sort, find and end, a page of graphs for
//! the processor, memory, disks, network and graphics, and the file systems' space, full screen
//! in any terminal. It reads through rivet-meter, as Rivet Gauge and Rivet Shell do, so the
//! numbers match theirs, and it runs wherever that crate reads: Linux, and FreeBSD with what
//! FreeBSD gives.

mod sample;
mod tui;

use std::process::ExitCode;
use std::time::Duration;

const HELP: &str = "gaugectl: watch the processor, memory, disks and network, and end processes, in a terminal

Usage:
  gaugectl                   Processes, Resources and File Systems, full screen
  gaugectl --every SECONDS   Read again this often, from 1 to 60 (2 when not given)
  gaugectl --no-mouse        Leave the mouse to the terminal, to select and copy text
  gaugectl -h, --help        This help
  gaugectl -V, --version     The version

Processes sorts, finds, ends, pauses and reprioritizes them, as a list or a tree. Resources
graphs the processor and each core, memory and swap, disks, the network and graphics. File
Systems shows each one's space. Press ? inside for the keys.

Colors are left out when NO_COLOR is set.";

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("gaugectl: {msg}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let mut every = Duration::from_secs(2);
    let mut mouse = true;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("gaugectl {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--no-mouse" => mouse = false,
            "--every" => match args.next().and_then(|s| s.parse::<u64>().ok()).filter(|s| (1..=60).contains(s)) {
                Some(s) => every = Duration::from_secs(s),
                None => return fail("--every takes a number of seconds from 1 to 60"),
            },
            other => return fail(format!("unknown option {other} (see gaugectl --help)")),
        }
    }
    tui::run(every, mouse)
}
