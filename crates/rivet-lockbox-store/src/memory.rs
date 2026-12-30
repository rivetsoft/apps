//! Keeping key material out of core files, swap and other processes' reach where the system
//! allows it.

/// Makes this process undumpable (no core files, and no `ptrace` from other processes of the
/// same user without privileges) and sets its core size limit to nothing. Called first by every
/// program that holds a key or password.
pub fn harden_process() {
    let none = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: setrlimit and prctl take plain values and change only this process.
    unsafe {
        libc::setrlimit(libc::RLIMIT_CORE, &none);
        #[cfg(target_os = "linux")]
        libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0);
    }
    #[cfg(target_os = "freebsd")]
    {
        let mut disable: libc::c_int = libc::PROC_TRACE_CTL_DISABLE;
        // SAFETY: procctl on this process, with a pointer to an int it reads.
        unsafe {
            libc::procctl(libc::P_PID, 0, libc::PROC_TRACE_CTL, (&mut disable as *mut libc::c_int).cast());
        }
    }
}

/// Fixed-size key material on the heap, locked into memory where the limit allows, and zeroed
/// before it's unlocked and freed.
pub(crate) struct Locked<const N: usize> {
    bytes: Box<[u8; N]>,
    locked: bool,
}

impl<const N: usize> Locked<N> {
    pub(crate) fn zeroed() -> Self {
        let bytes = Box::new([0u8; N]);
        // SAFETY: the pointer and length are the box's own, alive until drop, which unlocks it.
        let locked = unsafe { libc::mlock(bytes.as_ptr().cast(), N) } == 0;
        Self { bytes, locked }
    }

    pub(crate) fn bytes(&self) -> &[u8; N] {
        &self.bytes
    }

    pub(crate) fn bytes_mut(&mut self) -> &mut [u8; N] {
        &mut self.bytes
    }
}

impl<const N: usize> Drop for Locked<N> {
    fn drop(&mut self) {
        zeroize::Zeroize::zeroize(&mut *self.bytes);
        if self.locked {
            // SAFETY: the same range locked in `zeroed`, still owned here.
            unsafe { libc::munlock(self.bytes.as_ptr().cast(), N) };
        }
    }
}
