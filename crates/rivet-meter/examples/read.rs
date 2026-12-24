//! Prints what a reading holds and how long one takes: `cargo run --release -p rivet-meter --example read`.

use std::time::{Duration, Instant};

use rivet_meter::{Meter, Want};

fn main() {
    let mut m = Meter::new();
    m.read(Want::ALL);
    std::thread::sleep(Duration::from_secs(1));
    for (name, want) in [
        ("without processes", Want::default()),
        ("with processes", Want { tasks: true, ..Want::default() }),
        ("file systems", Want { disks: true, ..Want::default() }),
        ("sensors", Want { sensors: true, ..Want::default() }),
        ("graphics", Want { gpus: true, ..Want::default() }),
        ("everything", Want::ALL),
    ] {
        let runs = 20;
        let cpu_before = cpu_time();
        let start = Instant::now();
        let mut r = m.read(want);
        for _ in 1..runs {
            r = m.read(want);
        }
        let each = start.elapsed() / runs;
        let cpu = (cpu_time() - cpu_before) / runs;
        println!("{name}: {each:?} a reading, {cpu:?} of it on the processor ({} processes, {} cores, {} sensors, {} GPUs, {} file systems)", r.tasks.len(), r.cores.len(), r.sensors.len(), r.gpus.len(), r.disks.len());
    }
    let r = m.read(Want::ALL);
    println!("processor {:.1}%, load {:?}, memory {:?}, battery {:?}", r.cpu, r.load, r.memory.map(|m| m.used()), r.battery);
    for s in &r.sensors {
        println!("  {} {}: {}", s.chip, s.label, s.value);
    }
    for g in &r.gpus {
        println!("  {g:?}");
    }
}

/// The processor time this process has used, in user and kernel mode.
fn cpu_time() -> Duration {
    // SAFETY: rusage is plain data that getrusage fills in.
    let mut u: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: u is a valid rusage.
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut u) };
    let t = |v: libc::timeval| Duration::from_secs(v.tv_sec as u64) + Duration::from_micros(v.tv_usec as u64);
    t(u.ru_utime) + t(u.ru_stime)
}
