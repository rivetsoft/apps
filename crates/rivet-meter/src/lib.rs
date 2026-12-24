//! How busy the computer is, with no interface: the processor as a whole and each core (and its
//! clock), the load, memory and swap, each disk's and network interface's traffic, the file
//! systems' space, temperatures and fans, the battery, graphics cards where it's cheap to ask,
//! and every process with its share of the processor, memory, disk traffic, threads, owner,
//! command and the app it belongs to. It also acts on processes: signals, priority, ending a
//! whole tree, and what files and sockets one has open.
//!
//! Rivet Gauge shows it and Rivet Shell's panel and widgets read from it, so the numbers match.
//! Nothing here draws, so a terminal front end can use it as it is.
//!
//! Most numbers are rates, so they take two readings: a [Meter] keeps the last one and gives each
//! [Reading] against it. [Watch] reads on a thread of its own at a chosen rate, so a window never
//! waits for /proc. Linux reads /proc and /sys; on FreeBSD the processor, memory, uptime and the
//! process list come from `rivet_xdg::system`, the battery from ACPI's sysctls, and the rest is
//! empty, so readouts hide themselves.

mod act;
mod history;
#[cfg(target_os = "freebsd")]
mod freebsd;
#[cfg(target_os = "linux")]
mod linux;
mod tree;
mod watch;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;

pub use act::{Open, Signal, kill_tree, open_files, renice, send};
pub use history::History;
pub use rivet_xdg::system::Memory;
pub use tree::tree;
pub use watch::Watch;

/// How busy the whole processor is, for a readout that only wants that one number (the panel).
#[derive(Debug, Default)]
pub struct Cpu {
    last: Option<(u64, u64)>,
}

impl Cpu {
    /// The share of the processor busy since the last call, from 0 to 100 (0 the first time).
    pub fn read(&mut self) -> f32 {
        let Some(now) = rivet_xdg::system::cpu_ticks() else { return 0.0 };
        let pct = self.last.and_then(|before| rivet_xdg::system::busy(before, now)).unwrap_or(0.0);
        self.last = Some(now);
        pct
    }
}

/// Memory and swap now (None where it can't be read).
pub fn memory() -> Option<Memory> {
    rivet_xdg::system::memory()
}

/// What a process is doing, as the kernel says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum State {
    Running,
    #[default]
    Sleeping,
    /// Waiting for a disk or a device, and can't be woken until it's done.
    Waiting,
    Stopped,
    /// Ended, but its parent hasn't noticed yet.
    Zombie,
    Idle,
}

impl State {
    pub fn from_letter(c: char) -> State {
        match c {
            'R' => State::Running,
            'D' => State::Waiting,
            'T' | 't' => State::Stopped,
            'Z' | 'X' => State::Zombie,
            'I' => State::Idle,
            _ => State::Sleeping,
        }
    }
}

/// One process.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Task {
    pub pid: u32,
    pub ppid: u32,
    /// Its short name, as `ps` shows it.
    pub name: String,
    /// The command it was started with, its arguments separated by spaces (empty when hidden).
    pub command: String,
    pub uid: u32,
    /// Its owner's login name, else the number.
    pub user: String,
    pub state: State,
    /// Its share of the whole processor since the last reading, from 0 to 100.
    pub cpu: f32,
    /// The memory it holds of its own (resident and not shared), in bytes.
    pub memory: u64,
    /// What it read from and wrote to disks since the last reading, in bytes a second (0 for
    /// another user's process, which can't be read).
    pub io: Flow,
    pub threads: u32,
    /// Its niceness, from -20 (first in line) to 19 (last).
    pub nice: i32,
    /// Seconds after the computer started that it started.
    pub started: u64,
    /// The app it belongs to, from its control group: a Flatpak's id, or the launcher's name for
    /// the app (empty when it isn't in an app's group).
    pub app: String,
    pub flatpak: bool,
}

/// Bytes a second, two ways: read and written for disks, received and sent for the network.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flow {
    /// Read from the disks, or received.
    pub inward: u64,
    /// Written to the disks, or sent.
    pub outward: u64,
}

/// One device's traffic: a disk, or a network interface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Device {
    pub name: String,
    pub flow: Flow,
    /// A network interface that's wireless.
    pub wireless: bool,
}

/// One mounted file system.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Disk {
    pub device: String,
    pub mount: PathBuf,
    /// Its kind, such as ext4 or btrfs.
    pub kind: String,
    pub total: u64,
    /// What a person may still write there.
    pub free: u64,
}

impl Disk {
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.free)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SensorKind {
    /// Degrees Celsius.
    #[default]
    Temperature,
    /// Turns a minute.
    Fan,
}

/// A temperature or a fan, from the kernel's hardware monitors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sensor {
    /// The chip, such as k10temp, coretemp, amdgpu or nvme.
    pub chip: String,
    /// What it measures, such as Tctl or Composite (else temp1, fan1).
    pub label: String,
    pub kind: SensorKind,
    pub value: f32,
}

/// The battery, when there is one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Battery {
    pub percent: u32,
    /// Charging, or full on the charger.
    pub charging: bool,
    /// The power going in or out, in watts, when the battery says.
    pub watts: Option<f32>,
}

/// A graphics card, with what's cheap to ask: AMD's and Intel's from /sys, NVIDIA's from
/// nvidia-smi when it's installed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gpu {
    pub name: String,
    /// Its share busy, from 0 to 100, when the driver says.
    pub busy: Option<f32>,
    pub vram_used: Option<u64>,
    pub vram_total: Option<u64>,
    /// Degrees Celsius.
    pub temperature: Option<f32>,
}

/// Everything read at one moment. Rates are against the reading before; the first reading has
/// none (0).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    pub cpu: f32,
    /// Each core's share busy, from 0 to 100.
    pub cores: Vec<f32>,
    /// Each core's clock in MHz, in the same order (0: not known).
    pub mhz: Vec<u32>,
    /// The load over the last 1, 5 and 15 minutes.
    pub load: [f32; 3],
    pub memory: Option<Memory>,
    /// All disks together, and each one.
    pub disk: Flow,
    pub disk_devices: Vec<Device>,
    /// All network interfaces together (not loopback or virtual ones), and each one.
    pub net: Flow,
    pub interfaces: Vec<Device>,
    pub battery: Option<Battery>,
    /// Empty unless asked for ([Want::tasks]).
    pub tasks: Vec<Task>,
    /// Empty unless asked for ([Want::disks]).
    pub disks: Vec<Disk>,
    /// Empty unless asked for ([Want::sensors]).
    pub sensors: Vec<Sensor>,
    /// Empty unless asked for ([Want::gpus]).
    pub gpus: Vec<Gpu>,
    /// Seconds since the computer started.
    pub uptime: u64,
}

/// What a reading includes besides the processor, memory, load, battery and the rates, which
/// always come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Want {
    pub tasks: bool,
    pub disks: bool,
    pub sensors: bool,
    pub gpus: bool,
}

impl Want {
    pub const ALL: Want = Want { tasks: true, disks: true, sensors: true, gpus: true };
}

/// A process's processor ticks and disk bytes (read, written) at the last reading.
type Spent = (u64, Option<(u64, u64)>);

/// What doesn't change while a process runs, read once: its name, command, owner and app.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[derive(Clone, Debug, Default)]
struct Known {
    name: String,
    command: String,
    uid: u32,
    user: String,
    app: String,
    flatpak: bool,
}

/// Reads the computer again and again, keeping what the next reading's rates are counted from.
// On FreeBSD only the processor and the process list are read, so most of this goes unused.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[derive(Debug, Default)]
pub struct Meter {
    total: Option<(u64, u64)>,
    cores: Vec<(u64, u64)>,
    /// Each process's processor ticks and disk bytes, by its pid and start, so a pid used again
    /// starts over.
    ticks: HashMap<(u32, u64), (Spent, std::sync::Arc<Known>)>,
    disks: HashMap<String, (u64, u64)>,
    nets: HashMap<String, (u64, u64)>,
    at: Option<Instant>,
    users: HashMap<u32, String>,
    /// The temperatures and fans last read, and when.
    sensors: Vec<Sensor>,
    sensors_at: Option<Instant>,
}

impl Meter {
    pub fn new() -> Meter {
        Meter::default()
    }

    pub fn read(&mut self, want: Want) -> Reading {
        let now = Instant::now();
        let secs = self.at.map(|a| now.duration_since(a).as_secs_f64()).filter(|s| *s > 0.0);
        self.at = Some(now);
        let total = rivet_xdg::system::cpu_ticks();
        let spent = match (self.total, total) {
            (Some(a), Some(b)) => b.0.checked_sub(a.0),
            _ => None,
        };
        let cpu = match (self.total, total) {
            (Some(a), Some(b)) => rivet_xdg::system::busy(a, b).unwrap_or(0.0),
            _ => 0.0,
        };
        self.total = total;
        let mut r = Reading { cpu, memory: memory(), uptime: rivet_xdg::system::uptime().unwrap_or(0), ..Reading::default() };
        self.platform(&mut r, want, spent, secs);
        r
    }

    /// A user's login name, looked up once.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    fn user(&mut self, uid: u32) -> String {
        self.users.entry(uid).or_insert_with(|| act::user_name(uid).unwrap_or_else(|| uid.to_string())).clone()
    }

    #[cfg(not(target_os = "linux"))]
    fn platform(&mut self, r: &mut Reading, want: Want, _spent: Option<u64>, _secs: Option<f64>) {
        if want.tasks {
            r.tasks = rivet_xdg::system::processes().into_iter().map(|p| Task { pid: p.pid, ppid: p.ppid, name: p.name, ..Task::default() }).collect();
        }
    }
}

/// The battery now, as the panel shows it: the first system battery (not a mouse's or a
/// keyboard's).
pub fn battery() -> Option<Battery> {
    #[cfg(target_os = "linux")]
    {
        linux::battery()
    }
    #[cfg(target_os = "freebsd")]
    {
        freebsd::battery()
    }
    #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
    {
        None
    }
}

/// A rate in bytes a second between two counters, read `secs` apart.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn rate(before: Option<(u64, u64)>, now: Option<(u64, u64)>, secs: Option<f64>) -> Flow {
    match (before, now, secs) {
        (Some(a), Some(b), Some(s)) => Flow { inward: (b.0.saturating_sub(a.0) as f64 / s) as u64, outward: (b.1.saturating_sub(a.1) as f64 / s) as u64 },
        _ => Flow::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_need_two_readings() {
        assert_eq!(rate(None, Some((10, 10)), Some(1.0)), Flow::default());
        assert_eq!(rate(Some((1000, 0)), Some((3000, 500)), Some(2.0)), Flow { inward: 1000, outward: 250 });
        assert_eq!(rate(Some((3000, 0)), Some((1000, 0)), Some(1.0)), Flow::default(), "a counter that went back (a disk taken out) isn't a rate");
    }

    #[test]
    fn states_from_the_kernels_letters() {
        assert_eq!(State::from_letter('R'), State::Running);
        assert_eq!(State::from_letter('D'), State::Waiting);
        assert_eq!(State::from_letter('Z'), State::Zombie);
        assert_eq!(State::from_letter('S'), State::Sleeping);
    }

    #[test]
    fn this_computer_reads() {
        let mut m = Meter::new();
        let first = m.read(Want::ALL);
        std::thread::sleep(std::time::Duration::from_millis(50));
        let r = m.read(Want::ALL);
        assert!((0.0..=100.0).contains(&r.cpu));
        if cfg!(target_os = "linux") {
            assert!(!r.cores.is_empty() && r.cores.iter().all(|c| (0.0..=100.0).contains(c)), "{:?}", r.cores);
            assert_eq!(r.mhz.len(), r.cores.len());
            assert!(r.memory.is_some_and(|m| m.total > 0));
            let me = r.tasks.iter().find(|t| t.pid == std::process::id()).expect("this test's own process");
            assert!(me.memory > 0 && me.threads >= 1 && !me.user.is_empty() && me.command.contains("rivet_meter"), "{me:?}");
            assert!(first.tasks.iter().all(|t| t.cpu == 0.0), "the first reading has no rates");
            assert!(r.disks.iter().all(|d| d.free <= d.total));
            assert!(r.load.iter().all(|l| *l >= 0.0));
        }
    }
}
