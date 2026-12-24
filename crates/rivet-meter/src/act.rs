//! Acting on processes: signals, priority, ending a whole tree, and what one has open.

use std::io;
use std::path::PathBuf;

/// What to tell a process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Signal {
    /// Ask it to end, so it can save and close (SIGTERM).
    End,
    /// End it now, whatever it's doing (SIGKILL).
    Kill,
    /// Pause it (SIGSTOP).
    Stop,
    /// Let a paused process go on (SIGCONT).
    Continue,
}

impl Signal {
    fn number(self) -> libc::c_int {
        match self {
            Signal::End => libc::SIGTERM,
            Signal::Kill => libc::SIGKILL,
            Signal::Stop => libc::SIGSTOP,
            Signal::Continue => libc::SIGCONT,
        }
    }
}

/// A pid a person can act on: never 0 or 1 (every process in the group, and init).
fn checked(pid: u32) -> io::Result<libc::pid_t> {
    if pid <= 1 || pid > i32::MAX as u32 {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    }
    Ok(pid as libc::pid_t)
}

/// Send a process a signal.
pub fn send(pid: u32, signal: Signal) -> io::Result<()> {
    let pid = checked(pid)?;
    // SAFETY: kill only takes numbers.
    if unsafe { libc::kill(pid, signal.number()) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

/// Send a process and every process under it a signal, the deepest first, so a parent can't
/// start a new child in the meantime. Gives how many were sent it.
pub fn kill_tree(pid: u32, signal: Signal) -> io::Result<usize> {
    checked(pid)?;
    let all = rivet_xdg::system::processes();
    let mut order = vec![pid];
    let mut i = 0;
    while i < order.len() {
        let parent = order[i];
        let kids: Vec<u32> = all.iter().filter(|p| p.ppid == parent && p.pid != parent && !order.contains(&p.pid)).map(|p| p.pid).collect();
        order.extend(kids);
        i += 1;
    }
    let mut sent = 0;
    for p in order.iter().skip(1).rev() {
        if send(*p, signal).is_ok() {
            sent += 1;
        }
    }
    send(pid, signal)?;
    Ok(sent + 1)
}

/// Change a process's niceness, from -20 (first in line) to 19 (last). Going below where it is
/// takes being root.
pub fn renice(pid: u32, nice: i32) -> io::Result<()> {
    let pid = checked(pid)?;
    // SAFETY: setpriority only takes numbers.
    if unsafe { libc::setpriority(libc::PRIO_PROCESS as _, pid as _, nice.clamp(-20, 19)) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

/// Something a process has open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Open {
    File(PathBuf),
    /// A network connection or a listening port, as "TCP 127.0.0.1:7718 → 10.0.0.2:51234"; or
    /// a local socket, by its path when it has one.
    Socket(String),
    Pipe,
    /// Anything else the kernel names (anon_inode:[eventfd], /dev/…).
    Other(String),
}

/// What a process has open, by file descriptor. Only this user's processes can be read
/// (else empty), and only on Linux.
pub fn open_files(pid: u32) -> Vec<(u32, Open)> {
    #[cfg(target_os = "linux")]
    {
        crate::linux::open_files(pid)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = pid;
        Vec::new()
    }
}

/// A user's login name, from the system's user list (NSS: /etc/passwd, LDAP, systemd-homed).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn user_name(uid: u32) -> Option<String> {
    // SAFETY: passwd is plain data that getpwuid_r fills in.
    let mut pw: libc::passwd = unsafe { std::mem::zeroed() };
    let mut buf = vec![0 as libc::c_char; 4096];
    let mut out: *mut libc::passwd = std::ptr::null_mut();
    // SAFETY: pw, buf and out are valid for the call, and buf.len() is its size.
    let r = unsafe { libc::getpwuid_r(uid, &mut pw, buf.as_mut_ptr(), buf.len(), &mut out) };
    if r != 0 || out.is_null() || pw.pw_name.is_null() {
        return None;
    }
    // SAFETY: pw_name points into buf, NUL-terminated.
    let name = unsafe { std::ffi::CStr::from_ptr(pw.pw_name) }.to_string_lossy().into_owned();
    (!name.is_empty()).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_the_whole_group_or_init() {
        assert_eq!(send(0, Signal::End).unwrap_err().kind(), io::ErrorKind::InvalidInput);
        assert_eq!(send(1, Signal::Kill).unwrap_err().kind(), io::ErrorKind::InvalidInput);
        assert_eq!(kill_tree(1, Signal::Kill).unwrap_err().kind(), io::ErrorKind::InvalidInput);
        assert_eq!(renice(0, 10).unwrap_err().kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn ends_pauses_and_renices_a_process() {
        let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        renice(child.id(), 15).unwrap();
        send(child.id(), Signal::Stop).unwrap();
        send(child.id(), Signal::Continue).unwrap();
        send(child.id(), Signal::End).unwrap();
        let status = child.wait().unwrap();
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(status.signal(), Some(libc::SIGTERM));
    }

    #[test]
    fn ends_a_tree() {
        let mut sh = std::process::Command::new("sh").args(["-c", "sleep 30 & sleep 30 & wait"]).spawn().unwrap();
        // Give the shell a moment to start its children.
        for _ in 0..100 {
            if rivet_xdg::system::processes().iter().filter(|p| p.ppid == sh.id()).count() == 2 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        if cfg!(target_os = "linux") {
            assert_eq!(kill_tree(sh.id(), Signal::Kill).unwrap(), 3);
        } else {
            kill_tree(sh.id(), Signal::Kill).unwrap();
        }
        sh.wait().unwrap();
    }

    #[test]
    fn finds_root() {
        assert_eq!(user_name(0).as_deref(), Some("root"));
    }
}
