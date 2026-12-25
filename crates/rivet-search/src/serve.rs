//! The helper process: it indexes on one thread and answers on this one, a line at a time.
//!
//! Lines in: `q ID words…` asks, `rebuild` starts the index again. Lines out: one JSON object
//! per query answered, `{"id":…,"query":…,"hits":[…]}`. When its standard input closes (the
//! program that started it is gone) it ends.

use std::io::{BufRead, Write};
use std::os::fd::AsRawFd;
use std::process::ExitCode;
use std::sync::atomic::Ordering;

use crate::Config;

/// The most files a query is answered with.
pub const LIMIT: usize = 12;

/// Run the helper with these arguments (see `Config::to_args`) until standard input closes.
pub fn serve(args: &[String]) -> ExitCode {
    let Some(cfg) = Config::from_args(args) else {
        eprintln!("usage: index --root FOLDER [--root FOLDER…] [--exclude FOLDER…] [--dir FOLDER] [--max-mb N]");
        return ExitCode::from(2);
    };
    if std::fs::create_dir_all(&cfg.dir).is_err() {
        return ExitCode::FAILURE;
    }
    // One indexer per index: a second one (a second session) leaves it to the first.
    let Ok(lock) = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(cfg.dir.join("lock")) else { return ExitCode::FAILURE };
    // SAFETY: a lock on a file this holds open for as long as the process lives.
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return ExitCode::from(crate::client::TAKEN);
    }
    let Ok((shared, wake, _thread)) = crate::index::start(cfg) else { return ExitCode::FAILURE };
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let mut out = std::io::stdout().lock();
    // Until the lines end: the reader's side of the channel is dropped with standard input.
    while let Ok(mut line) = rx.recv() {
        // Only the newest of the queries that came in while the last was answered.
        let mut rebuild = line == "rebuild";
        while let Ok(next) = rx.try_recv() {
            rebuild |= next == "rebuild";
            if next.starts_with("q ") || !line.starts_with("q ") {
                line = next;
            }
        }
        if rebuild {
            shared.rebuild.store(true, Ordering::Relaxed);
            wake.wake();
        }
        let Some((id, query)) = line.strip_prefix("q ").and_then(|r| r.split_once(' ')) else { continue };
        if let Ok(mut s) = shared.store.write()
            && !s.mapped()
        {
            s.remap();
        }
        let hits = match shared.store.read() {
            Ok(s) => crate::query::search(&s, query, LIMIT, &|| false),
            Err(_) => Vec::new(),
        };
        let answer = crate::client::Answer { id: id.parse().unwrap_or(0), query: query.to_string(), hits };
        if writeln!(out, "{}", answer.json()).and_then(|()| out.flush()).is_err() {
            break;
        }
    }
    shared.stop.store(true, Ordering::Relaxed);
    wake.wake();
    drop(lock);
    ExitCode::SUCCESS
}
