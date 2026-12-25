//! How many files Softcore may have open at once. A login gives a program 1024, and allows
//! far more for the asking. A compositor needs the more: every client is a file, and so is
//! every shared-memory pool, every GPU buffer and every clipboard offer it is handed, so one
//! program that keeps a thousand of them would leave none for the next client, a cursor theme
//! or a program to start. Softcore asks for all it is allowed, and the programs it starts get
//! back what it was started with: some still size tables by that number.

use std::os::unix::process::CommandExt;
use std::sync::OnceLock;

/// The limit Softcore was started with: (soft, hard).
static AT_START: OnceLock<(libc::rlim_t, libc::rlim_t)> = OnceLock::new();

/// The soft limit to ask for, given the two at the start: the hard one, when it is more.
fn wanted(soft: libc::rlim_t, hard: libc::rlim_t) -> Option<libc::rlim_t> {
    (soft < hard).then_some(hard)
}

/// Ask for as many open files as Softcore is allowed.
pub fn raise() {
    let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0 {
        return;
    }
    if AT_START.set((limit.rlim_cur, limit.rlim_max)).is_err() {
        return;
    }
    let Some(more) = wanted(limit.rlim_cur, limit.rlim_max) else { return };
    let asked = libc::rlimit { rlim_cur: more, rlim_max: limit.rlim_max };
    if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &asked) } != 0 {
        tracing::warn!("couldn't raise the limit on open files past {}: {}", limit.rlim_cur, std::io::Error::last_os_error());
    }
}

/// For a program Softcore starts: the limit Softcore itself was started with.
pub fn restore(command: &mut std::process::Command) {
    let Some(&(soft, hard)) = AT_START.get() else { return };
    // Safety: setrlimit is all that runs between fork and exec, and it is async-signal-safe.
    unsafe {
        command.pre_exec(move || {
            libc::setrlimit(libc::RLIMIT_NOFILE, &libc::rlimit { rlim_cur: soft, rlim_max: hard });
            Ok(())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn softcore_asks_for_all_the_files_it_is_allowed() {
        assert_eq!(wanted(1024, 524_288), Some(524_288));
        // Nothing to ask for when it has them already, or when a login allows no more.
        assert_eq!(wanted(524_288, 524_288), None);
        assert_eq!(wanted(1024, 1024), None);
    }

    #[test]
    fn a_program_softcore_starts_has_the_limit_softcore_started_with() {
        let mut before = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        assert_eq!(unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut before) }, 0);
        raise();
        let mut command = std::process::Command::new("sh");
        command.args(["-c", "ulimit -n"]);
        restore(&mut command);
        let out = command.output().unwrap();
        let said = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let expected = if before.rlim_cur == libc::RLIM_INFINITY { "unlimited".to_string() } else { before.rlim_cur.to_string() };
        assert_eq!(said, expected);
    }
}
