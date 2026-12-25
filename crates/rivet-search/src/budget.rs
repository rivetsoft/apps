//! Keeping out of the way. The indexing thread runs at the lowest CPU priority and, on Linux,
//! the idle disk class, so anything else on the computer goes first. It rests after each file
//! for as long as the file took, so even with the computer to itself it uses half a core at
//! most. And it stops altogether while the computer runs on its battery, or while the rest of
//! the computer is busy (a game, a build).

use std::time::{Duration, Instant};

/// Why indexing is waiting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pause {
    Battery,
    Busy,
}

/// The share of the whole processor other programs may use before indexing stops, and the
/// share it waits for before going on.
const BUSY: f32 = 35.0;
const CALM: f32 = 25.0;
/// How often the battery and the processor are looked at while there's work.
const LOOK: Duration = Duration::from_secs(5);

/// Put the calling thread at the lowest priorities. On Linux that is this thread alone, so
/// the thread that answers queries stays quick; elsewhere it is the process.
pub fn lower() {
    // SAFETY: plain system calls on the calling thread; a refusal changes nothing.
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 19);
        #[cfg(target_os = "linux")]
        {
            // The idle disk class: IOPRIO_WHO_PROCESS 1, this thread, class 3.
            libc::syscall(libc::SYS_ioprio_set, 1, 0, 3 << 13);
        }
    }
}

/// The processor time this thread has used.
fn own_time() -> Duration {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: fills in the timespec.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) };
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

/// Tests turn the rests and pauses off here rather than through the environment.
#[cfg(test)]
pub static OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub struct Budget {
    /// Off for measuring and tests (`RIVET_SEARCH_BUDGET=off`): no rests and no pauses.
    off: bool,
    looked: Option<Instant>,
    ticks: Option<(u64, u64)>,
    own: Duration,
    pause: Option<Pause>,
    cores: f32,
}

impl Budget {
    pub fn new() -> Budget {
        let off = std::env::var("RIVET_SEARCH_BUDGET").is_ok_and(|v| v == "off");
        #[cfg(test)]
        let off = off || OFF.load(std::sync::atomic::Ordering::Relaxed);
        Budget { off, looked: None, ticks: None, own: own_time(), pause: None, cores: std::thread::available_parallelism().map_or(1.0, |n| n.get() as f32) }
    }

    /// Whether indexing should wait, looked at every few seconds at most.
    pub fn pause(&mut self) -> Option<Pause> {
        if self.off {
            return None;
        }
        let now = Instant::now();
        if self.looked.is_some_and(|t| now.duration_since(t) < LOOK) {
            return self.pause;
        }
        let wall = self.looked.map(|t| now.duration_since(t));
        self.looked = Some(now);
        let (ticks, own) = (rivet_xdg::system::cpu_ticks(), own_time());
        // How busy everything else was since the last look: all of it, less this thread's share.
        let others = match (self.ticks, ticks, wall) {
            (Some(a), Some(b), Some(wall)) if wall > Duration::from_millis(500) => rivet_xdg::system::busy(a, b).map(|all| (all - 100.0 * (own - self.own).as_secs_f32() / (wall.as_secs_f32() * self.cores)).max(0.0)),
            _ => None,
        };
        (self.ticks, self.own) = (ticks, own);
        let on_battery = rivet_meter::battery().is_some_and(|b| !b.charging);
        self.pause = if on_battery {
            Some(Pause::Battery)
        } else {
            match (others, self.pause) {
                (Some(o), Some(Pause::Busy)) if o > CALM => Some(Pause::Busy),
                (Some(o), _) if o > BUSY => Some(Pause::Busy),
                _ => None,
            }
        };
        self.pause
    }

    /// Rest after work that took `took`.
    pub fn rest(&self, took: Duration) {
        if !self.off {
            std::thread::sleep(took.min(Duration::from_secs(2)));
        }
    }
}
