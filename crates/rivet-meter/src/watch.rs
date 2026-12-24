//! Reading on a thread of its own, so a window never waits for /proc.

use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use crate::{Meter, Reading, Want};

struct Shared {
    latest: Option<Arc<Reading>>,
    every: Duration,
    want: Want,
    /// Read now, without waiting out the interval.
    now: bool,
    stop: bool,
}

/// A thread that reads every `every` and keeps the latest [Reading]. Dropping it stops it.
pub struct Watch {
    shared: Arc<(Mutex<Shared>, Condvar)>,
}

impl Watch {
    /// Start reading. `woken` runs after each reading (a window asks for a repaint there).
    pub fn start(every: Duration, want: Want, woken: impl Fn() + Send + 'static) -> Watch {
        let shared = Arc::new((Mutex::new(Shared { latest: None, every, want, now: false, stop: false }), Condvar::new()));
        let theirs = shared.clone();
        let started = std::thread::Builder::new().name("rivet-meter".into()).spawn(move || {
            let mut meter = Meter::new();
            loop {
                let want = match theirs.0.lock() {
                    Ok(s) if !s.stop => s.want,
                    _ => return,
                };
                let r = Arc::new(meter.read(want));
                let Ok(mut s) = theirs.0.lock() else { return };
                s.latest = Some(r);
                drop(s);
                woken();
                let Ok(s) = theirs.0.lock() else { return };
                let every = s.every;
                let (mut s, _) = match theirs.1.wait_timeout_while(s, every, |s| !s.stop && !s.now) {
                    Ok(x) => x,
                    Err(_) => return,
                };
                if s.stop {
                    return;
                }
                s.now = false;
            }
        });
        if let Err(e) = started {
            eprintln!("rivet-meter: couldn't start reading: {e}");
        }
        Watch { shared }
    }

    /// The latest reading, None until the first one.
    pub fn latest(&self) -> Option<Arc<Reading>> {
        self.shared.0.lock().ok().and_then(|s| s.latest.clone())
    }

    pub fn set_every(&self, every: Duration) {
        self.change(|s| s.every = every);
    }

    /// What the readings include; a change reads again at once.
    pub fn set_want(&self, want: Want) {
        let differs = self.shared.0.lock().is_ok_and(|s| s.want != want);
        if differs {
            self.change(|s| {
                s.want = want;
                s.now = true;
            });
        }
    }

    /// Read again now (after ending a process, say).
    pub fn refresh(&self) {
        self.change(|s| s.now = true);
    }

    fn change(&self, f: impl FnOnce(&mut Shared)) {
        if let Ok(mut s) = self.shared.0.lock() {
            f(&mut s);
        }
        self.shared.1.notify_all();
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.change(|s| s.stop = true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn reads_and_reads_again_when_asked() {
        let n = Arc::new(AtomicUsize::new(0));
        let seen = n.clone();
        let w = Watch::start(Duration::from_secs(60), Want::default(), move || {
            seen.fetch_add(1, Ordering::SeqCst);
        });
        let wait = |count: usize| {
            for _ in 0..200 {
                if n.load(Ordering::SeqCst) >= count {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            false
        };
        assert!(wait(1) && w.latest().is_some());
        w.refresh();
        assert!(wait(2));
        w.set_want(Want { tasks: true, ..Want::default() });
        assert!(wait(3));
    }
}
