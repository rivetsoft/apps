/// How much memory a process uses, in bytes, from `/proc/PID/smaps_rollup` on Linux. FreeBSD
/// gives the resident size only, so there `pss` and `anon` are the resident size too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    /// Resident: in memory now, counting shared pages in full.
    pub rss: u64,
    /// Proportional: shared pages split between the processes sharing them. The fairest single
    /// number for "how much does this app cost".
    pub pss: u64,
    /// The private, anonymous part (the heap, textures, buffers): what the app itself holds.
    pub anon: u64,
    /// Swapped out.
    pub swap: u64,
}

impl Usage {
    /// This process.
    pub fn now() -> Option<Usage> {
        Self::of(std::process::id())
    }

    /// Another process (one of the user's own; others' can't be read).
    #[cfg(not(target_os = "freebsd"))]
    pub fn of(pid: u32) -> Option<Usage> {
        Self::read(&format!("/proc/{pid}/smaps_rollup"))
    }

    #[cfg(target_os = "freebsd")]
    pub fn of(pid: u32) -> Option<Usage> {
        let mib = [libc::CTL_KERN, libc::KERN_PROC, libc::KERN_PROC_PID, pid as libc::c_int];
        // SAFETY: kinfo_proc is plain data that sysctl fills in.
        let mut k: libc::kinfo_proc = unsafe { std::mem::zeroed() };
        let mut len = std::mem::size_of::<libc::kinfo_proc>();
        // SAFETY: k holds len bytes.
        let r = unsafe { libc::sysctl(mib.as_ptr(), 4, (&raw mut k).cast(), &mut len, std::ptr::null(), 0) };
        if r != 0 || len != std::mem::size_of::<libc::kinfo_proc>() || k.ki_structsize as usize != len {
            return None;
        }
        // SAFETY: getpagesize can't fail.
        let rss = k.ki_rssize as u64 * unsafe { libc::getpagesize() } as u64;
        Some(Usage { rss, pss: rss, anon: rss, swap: 0 })
    }

    #[cfg(not(target_os = "freebsd"))]
    fn read(path: &str) -> Option<Usage> {
        Some(Self::parse(&std::fs::read_to_string(path).ok()?))
    }

    #[cfg_attr(target_os = "freebsd", allow(dead_code))]
    fn parse(text: &str) -> Usage {
        let mut u = Usage::default();
        for line in text.lines() {
            let Some((key, rest)) = line.split_once(':') else { continue };
            let kb: u64 = rest.split_whitespace().next().and_then(|n| n.parse().ok()).unwrap_or(0);
            match key {
                "Rss" => u.rss = kb * 1024,
                "Pss" => u.pss = kb * 1024,
                "Anonymous" => u.anon = kb * 1024,
                "Swap" => u.swap = kb * 1024,
                _ => {}
            }
        }
        u
    }

    /// One line for logs and checks: `rss 120.4 MB, pss 98.1 MB, anon 80.0 MB`.
    pub fn line(&self) -> String {
        let mb = |b: u64| b as f64 / 1e6;
        format!("rss {:.1} MB, pss {:.1} MB, anon {:.1} MB, swap {:.1} MB", mb(self.rss), mb(self.pss), mb(self.anon), mb(self.swap))
    }
}

/// The allocator's own view of this process's heap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Heap {
    /// Handed out and not yet freed.
    pub used: usize,
    /// Freed but still held by the allocator (what a trim could give back, at most).
    pub free: usize,
}

/// The heap as the C library sees it (glibc only; None elsewhere).
pub fn heap() -> Option<Heap> {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        // mallinfo2 is glibc 2.33 and later, and the portable builds link against 2.31, so it's
        // looked up when the program runs. Older glibc has only mallinfo, whose counts are
        // 32-bit (they wrap past 4 GB).
        type Mallinfo2 = unsafe extern "C" fn() -> libc::mallinfo2;
        static MALLINFO2: std::sync::OnceLock<Option<Mallinfo2>> = std::sync::OnceLock::new();
        let found = *MALLINFO2.get_or_init(|| {
            let sym = unsafe { libc::dlsym(libc::RTLD_DEFAULT, c"mallinfo2".as_ptr()) };
            (!sym.is_null()).then(|| unsafe { std::mem::transmute::<*mut libc::c_void, Mallinfo2>(sym) })
        });
        if let Some(mallinfo2) = found {
            let m = unsafe { mallinfo2() };
            return Some(Heap { used: m.uordblks + m.hblkhd, free: m.fordblks });
        }
        #[allow(deprecated)]
        let m = unsafe { libc::mallinfo() };
        Some(Heap { used: m.uordblks as u32 as usize + m.hblkhd as u32 as usize, free: m.fordblks as u32 as usize })
    }
    #[cfg(not(all(target_os = "linux", target_env = "gnu")))]
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_smaps_rollup() {
        let text = "55a0-7ffd ---p 00000000 00:00 0 [rollup]\nRss:              120000 kB\nPss:               98000 kB\nPss_Anon:          80000 kB\nAnonymous:         80500 kB\nSwap:                  0 kB\n";
        let u = Usage::parse(text);
        assert_eq!((u.rss, u.pss, u.anon, u.swap), (120000 * 1024, 98000 * 1024, 80500 * 1024, 0));
        assert!(Usage::now().is_some_and(|u| u.rss > 0 && u.pss > 0));
        // Only glibc says what its heap holds.
        assert!(heap().is_some_and(|h| h.used > 0) || !cfg!(all(target_os = "linux", target_env = "gnu")));
    }
}
