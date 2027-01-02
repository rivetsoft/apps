//! The programs Softcore starts and doesn't stop for (apps, the shell, the X11 server): each is
//! waited for once it has ended, so none is left behind as a zombie. Waiting for them one by one,
//! instead of ignoring SIGCHLD for them all, is what lets a library that runs a program for its
//! answer (`fc-match` for a font, `gsettings` for a setting) get one.

use std::os::fd::{FromRawFd, OwnedFd};
use std::process::Child;
use std::time::Duration;

use smithay::reexports::calloop::generic::Generic;
use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay::reexports::calloop::{Interest, LoopHandle, Mode, PostAction};

use crate::state::State;

/// Wait for a program without stopping for it, and do `then` once it has ended.
pub fn when_gone(handle: &LoopHandle<'static, State>, mut child: Child, then: impl FnOnce(&mut State) + 'static) {
    let mut then = Some(then);
    let added = match exit_watch(child.id() as libc::pid_t) {
        Some(gone) => handle
            .insert_source(Generic::new(gone, Interest::READ, Mode::Level), move |_, _, state| {
                let _ = child.wait();
                if let Some(then) = then.take() {
                    then(state);
                }
                Ok(PostAction::Remove)
            })
            .is_ok(),
        // A kernel that can't tell: looked at now and then.
        None => handle
            .insert_source(Timer::from_duration(LOOK), move |_, _, state| {
                if matches!(child.try_wait(), Ok(None)) {
                    return TimeoutAction::ToDuration(LOOK);
                }
                if let Some(then) = then.take() {
                    then(state);
                }
                TimeoutAction::Drop
            })
            .is_ok(),
    };
    if !added {
        tracing::warn!("can't tell when a program Softcore started ends");
    }
}

const LOOK: Duration = Duration::from_millis(250);

/// A file that becomes readable once the process has gone.
#[cfg(target_os = "linux")]
fn exit_watch(pid: libc::pid_t) -> Option<OwnedFd> {
    let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
    (fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd as i32) })
}

/// A file that becomes readable once the process has gone: a kqueue told of its exit. One
/// that has already gone is a kqueue with an event waiting.
#[cfg(target_os = "freebsd")]
fn exit_watch(pid: libc::pid_t) -> Option<OwnedFd> {
    use std::io;
    use std::os::fd::AsRawFd;
    let kq = unsafe { libc::kqueue() };
    if kq < 0 {
        return None;
    }
    let kq = unsafe { OwnedFd::from_raw_fd(kq) };
    let mut ev: libc::kevent = unsafe { std::mem::zeroed() };
    ev.ident = pid as libc::uintptr_t;
    ev.filter = libc::EVFILT_PROC;
    ev.flags = libc::EV_ADD | libc::EV_ONESHOT;
    ev.fflags = libc::NOTE_EXIT;
    let added = unsafe { libc::kevent(kq.as_raw_fd(), &ev, 1, std::ptr::null_mut(), 0, std::ptr::null()) };
    if added == 0 {
        return Some(kq);
    }
    if io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH) {
        return None;
    }
    // Already gone: a user event, triggered at once, says so.
    ev.ident = 0;
    ev.filter = libc::EVFILT_USER;
    ev.flags = libc::EV_ADD | libc::EV_ONESHOT;
    ev.fflags = libc::NOTE_TRIGGER;
    (unsafe { libc::kevent(kq.as_raw_fd(), &ev, 1, std::ptr::null_mut(), 0, std::ptr::null()) } == 0).then_some(kq)
}
