//! The computer's own numbers, with no interface: processor time, memory, how long it has been
//! up, and the processes running. Linux reads them from /proc; FreeBSD asks sysctl. Elsewhere
//! (and when something can't be read) each is None or empty, so a readout can hide itself
//! instead of showing 0.

use std::path::PathBuf;

/// Memory in bytes. `available` is what programs can still have without anything being swapped
/// out: free memory and the caches the system gives back on demand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Memory {
    pub total: u64,
    pub available: u64,
    pub swap_total: u64,
    pub swap_free: u64,
}

impl Memory {
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.available)
    }
}

/// One process: its parent, its short name (as `ps` shows it) and its program, when known.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Process {
    pub pid: u32,
    pub ppid: u32,
    pub name: String,
    pub exe: Option<PathBuf>,
}

/// All the processor time spent since boot and the idle part of it, in the system's own ticks.
/// Two readings apart give how busy the processor was between them.
pub fn cpu_ticks() -> Option<(u64, u64)> {
    imp::cpu_ticks()
}

/// How busy the processor was between two readings of [cpu_ticks], from 0 to 100.
pub fn busy(before: (u64, u64), after: (u64, u64)) -> Option<f32> {
    let (total, idle) = (after.0.checked_sub(before.0)?, after.1.checked_sub(before.1)?);
    (total > 0).then_some(100.0 * (1.0 - idle as f32 / total as f32))
}

pub fn memory() -> Option<Memory> {
    imp::memory()
}

/// Seconds since the computer started.
pub fn uptime() -> Option<u64> {
    imp::uptime()
}

pub fn process(pid: u32) -> Option<Process> {
    imp::process(pid)
}

/// Every process this user can see, without their programs (see [process] for one's).
pub fn processes() -> Vec<Process> {
    imp::processes()
}

/// This computer's name on the network.
pub fn host_name() -> Option<String> {
    uname(|u| &u.nodename)
}

/// The kernel's release, such as `6.18.2-arch1-1` or `15.2-RELEASE`.
pub fn kernel_release() -> Option<String> {
    uname(|u| &u.release)
}

fn uname(part: impl Fn(&libc::utsname) -> &[libc::c_char]) -> Option<String> {
    // SAFETY: utsname is plain data that uname fills in.
    let mut u: libc::utsname = unsafe { std::mem::zeroed() };
    // SAFETY: u is a valid utsname.
    if unsafe { libc::uname(&mut u) } != 0 {
        return None;
    }
    let bytes: Vec<u8> = part(&u).iter().take_while(|c| **c != 0).map(|c| *c as u8).collect();
    Some(String::from_utf8_lossy(&bytes).trim().to_string()).filter(|s| !s.is_empty())
}

/// The processor's name as its maker gives it.
pub fn cpu_model() -> Option<String> {
    imp::cpu_model().map(|m| m.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|m| !m.is_empty())
}

/// A process's current folder.
pub fn folder(pid: u32) -> Option<PathBuf> {
    imp::folder(pid)
}

/// The process group in front on a process's terminal (the shell's own, or the program it
/// started), when it has a terminal.
pub fn front_group(pid: u32) -> Option<u32> {
    imp::front_group(pid)
}

/// Whether a process with this short name is running.
pub fn running(name: &str) -> bool {
    processes().iter().any(|p| p.name == name)
}

#[cfg(target_os = "linux")]
mod imp {
    use super::{Memory, Process};

    fn read(path: &str) -> Option<String> {
        std::fs::read_to_string(path).ok()
    }

    pub fn cpu_ticks() -> Option<(u64, u64)> {
        parse_stat(&read("/proc/stat")?)
    }

    pub(super) fn parse_stat(text: &str) -> Option<(u64, u64)> {
        let line = text.lines().next()?.strip_prefix("cpu ")?;
        let v: Vec<u64> = line.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if v.len() < 4 {
            return None;
        }
        // Idle and waiting for the disk both count as idle.
        Some((v.iter().sum(), v[3] + v.get(4).copied().unwrap_or(0)))
    }

    pub fn memory() -> Option<Memory> {
        parse_meminfo(&read("/proc/meminfo")?)
    }

    pub(super) fn parse_meminfo(text: &str) -> Option<Memory> {
        let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(':')?.split_whitespace().next()?.parse::<u64>().ok()).map(|kb| kb * 1024);
        Some(Memory { total: get("MemTotal")?, available: get("MemAvailable")?, swap_total: get("SwapTotal").unwrap_or(0), swap_free: get("SwapFree").unwrap_or(0) })
    }

    pub fn cpu_model() -> Option<String> {
        let info = read("/proc/cpuinfo")?;
        ["model name", "Hardware", "cpu model"].iter().find_map(|k| info.lines().find_map(|l| l.split_once(':').filter(|(a, _)| a.trim() == *k).map(|(_, b)| b.trim().to_string())))
    }

    pub fn uptime() -> Option<u64> {
        read("/proc/uptime")?.split_whitespace().next()?.parse::<f64>().ok().map(|s| s as u64)
    }

    pub fn process(pid: u32) -> Option<Process> {
        let mut p = brief(pid)?;
        p.exe = std::fs::read_link(format!("/proc/{pid}/exe")).ok();
        Some(p)
    }

    fn brief(pid: u32) -> Option<Process> {
        let stat = read(&format!("/proc/{pid}/stat"))?;
        // The name sits in parentheses and may hold spaces, so read past the last one.
        let after = stat.get(stat.rfind(')')? + 2..)?;
        let ppid = after.split_whitespace().nth(1)?.parse().ok()?;
        let name = read(&format!("/proc/{pid}/comm")).map(|n| n.trim_end().to_string()).unwrap_or_default();
        Some(Process { pid, ppid, name, exe: None })
    }

    pub fn folder(pid: u32) -> Option<std::path::PathBuf> {
        std::fs::read_link(format!("/proc/{pid}/cwd")).ok()
    }

    pub fn front_group(pid: u32) -> Option<u32> {
        let stat = read(&format!("/proc/{pid}/stat"))?;
        let tpgid: i32 = stat.get(stat.rfind(')')? + 2..)?.split_whitespace().nth(5)?.parse().ok()?;
        (tpgid > 0).then_some(tpgid as u32)
    }

    pub fn processes() -> Vec<Process> {
        let Ok(rd) = std::fs::read_dir("/proc") else { return Vec::new() };
        rd.flatten().filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok()).filter_map(brief).collect()
    }
}

#[cfg(target_os = "freebsd")]
mod imp {
    use super::{Memory, Process};
    use std::ffi::{CStr, CString};

    /// A sysctl's raw value, by name.
    fn raw(name: &str) -> Option<Vec<u8>> {
        let c = CString::new(name).ok()?;
        let mut len = 0usize;
        // SAFETY: a null buffer asks for the size only.
        if unsafe { libc::sysctlbyname(c.as_ptr(), std::ptr::null_mut(), &mut len, std::ptr::null(), 0) } != 0 {
            return None;
        }
        let mut buf = vec![0u8; len];
        // SAFETY: buf holds len bytes, and len says so.
        if unsafe { libc::sysctlbyname(c.as_ptr(), buf.as_mut_ptr().cast(), &mut len, std::ptr::null(), 0) } != 0 {
            return None;
        }
        buf.truncate(len);
        Some(buf)
    }

    /// A number sysctl gives as 4 or 8 bytes.
    fn number(name: &str) -> Option<u64> {
        let b = raw(name)?;
        match b.len() {
            4 => Some(u32::from_ne_bytes(b.try_into().ok()?) as u64),
            8 => Some(u64::from_ne_bytes(b.try_into().ok()?)),
            _ => None,
        }
    }

    pub fn cpu_ticks() -> Option<(u64, u64)> {
        // user, nice, system, interrupt, idle: longs.
        let b = raw("kern.cp_time")?;
        const LONG: usize = std::mem::size_of::<libc::c_long>();
        let v: Vec<u64> = b.as_chunks::<LONG>().0.iter().map(|c| libc::c_long::from_ne_bytes(*c) as u64).collect();
        (v.len() == 5).then(|| (v.iter().sum(), v[4]))
    }

    pub fn memory() -> Option<Memory> {
        let page = number("hw.pagesize")?;
        let pages = |k: &str| number(&format!("vm.stats.vm.{k}")).unwrap_or(0) * page;
        // Free, plus the inactive and laundry queues, which the system takes back before it swaps.
        let available = pages("v_free_count") + pages("v_inactive_count") + pages("v_laundry_count");
        let (swap_total, swap_free) = swap().unwrap_or((0, 0));
        Some(Memory { total: number("hw.physmem")?, available, swap_total, swap_free })
    }

    fn swap() -> Option<(u64, u64)> {
        let out = std::process::Command::new("swapinfo").arg("-k").stderr(std::process::Stdio::null()).output().ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        let line = text.lines().skip(1).last()?;
        let w: Vec<u64> = line.split_whitespace().skip(1).take(3).filter_map(|x| x.parse().ok()).collect();
        (w.len() == 3).then(|| (w[0] * 1024, w[2] * 1024))
    }

    pub fn cpu_model() -> Option<String> {
        let b = raw("hw.model")?;
        Some(String::from_utf8_lossy(b.split(|c| *c == 0).next()?).into_owned())
    }

    pub fn uptime() -> Option<u64> {
        let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        // SAFETY: t is a valid timespec to fill.
        (unsafe { libc::clock_gettime(libc::CLOCK_UPTIME, &mut t) } == 0).then_some(t.tv_sec as u64)
    }

    /// kinfo_proc records from sysctl kern.proc: one process's, or every one's.
    fn kinfo(which: libc::c_int, arg: libc::c_int) -> Vec<libc::kinfo_proc> {
        let mib = [libc::CTL_KERN, libc::KERN_PROC, which, arg];
        let size = std::mem::size_of::<libc::kinfo_proc>();
        for _ in 0..3 {
            let mut len = 0usize;
            // SAFETY: a null buffer asks for the size only.
            if unsafe { libc::sysctl(mib.as_ptr(), 4, std::ptr::null_mut(), &mut len, std::ptr::null(), 0) } != 0 {
                return Vec::new();
            }
            // Room for a few more that start meanwhile.
            len += 16 * size;
            let mut out: Vec<libc::kinfo_proc> = Vec::with_capacity(len / size);
            // SAFETY: out has room for len bytes of records.
            if unsafe { libc::sysctl(mib.as_ptr(), 4, out.as_mut_ptr().cast(), &mut len, std::ptr::null(), 0) } != 0 {
                continue;
            }
            // SAFETY: the kernel wrote len bytes of whole records.
            unsafe { out.set_len(len / size) };
            // A different layout than the one compiled in: read nothing rather than garbage.
            if out.first().is_some_and(|k| k.ki_structsize as usize != size) {
                return Vec::new();
            }
            return out;
        }
        Vec::new()
    }

    fn from(k: &libc::kinfo_proc) -> Process {
        // SAFETY: ki_comm is NUL-terminated within its array.
        let name = unsafe { CStr::from_ptr(k.ki_comm.as_ptr()) }.to_string_lossy().into_owned();
        Process { pid: k.ki_pid as u32, ppid: k.ki_ppid as u32, name, exe: None }
    }

    pub fn process(pid: u32) -> Option<Process> {
        let mut p = kinfo(libc::KERN_PROC_PID, pid as libc::c_int).first().map(from)?;
        p.exe = pathname(pid);
        Some(p)
    }

    fn pathname(pid: u32) -> Option<std::path::PathBuf> {
        use std::os::unix::ffi::OsStringExt;
        let mib = [libc::CTL_KERN, libc::KERN_PROC, libc::KERN_PROC_PATHNAME, pid as libc::c_int];
        let mut buf = vec![0u8; libc::PATH_MAX as usize];
        let mut len = buf.len();
        // SAFETY: buf holds len bytes.
        if unsafe { libc::sysctl(mib.as_ptr(), 4, buf.as_mut_ptr().cast(), &mut len, std::ptr::null(), 0) } != 0 {
            return None;
        }
        buf.truncate(len);
        while buf.last() == Some(&0) {
            buf.pop();
        }
        (!buf.is_empty()).then(|| std::ffi::OsString::from_vec(buf).into())
    }

    pub fn processes() -> Vec<Process> {
        kinfo(libc::KERN_PROC_PROC, 0).iter().map(from).collect()
    }

    pub fn folder(pid: u32) -> Option<std::path::PathBuf> {
        use std::os::unix::ffi::OsStrExt;
        let mib = [libc::CTL_KERN, libc::KERN_PROC, libc::KERN_PROC_CWD, pid as libc::c_int];
        // SAFETY: kinfo_file is plain data; the kernel fills it.
        let mut f: libc::kinfo_file = unsafe { std::mem::zeroed() };
        let mut len = std::mem::size_of::<libc::kinfo_file>();
        // SAFETY: f holds len bytes.
        if unsafe { libc::sysctl(mib.as_ptr(), 4, (&mut f as *mut libc::kinfo_file).cast(), &mut len, std::ptr::null(), 0) } != 0 {
            return None;
        }
        // SAFETY: kf_path is NUL-terminated within its array.
        let path = unsafe { CStr::from_ptr(f.kf_path.as_ptr()) };
        (!path.is_empty()).then(|| std::ffi::OsStr::from_bytes(path.to_bytes()).into())
    }

    pub fn front_group(pid: u32) -> Option<u32> {
        let k = *kinfo(libc::KERN_PROC_PID, pid as libc::c_int).first()?;
        (k.ki_tpgid > 0).then_some(k.ki_tpgid as u32)
    }
}

#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
mod imp {
    use super::{Memory, Process};

    pub fn cpu_ticks() -> Option<(u64, u64)> {
        None
    }

    pub fn memory() -> Option<Memory> {
        None
    }

    pub fn cpu_model() -> Option<String> {
        None
    }

    pub fn uptime() -> Option<u64> {
        None
    }

    pub fn process(_pid: u32) -> Option<Process> {
        None
    }

    pub fn processes() -> Vec<Process> {
        Vec::new()
    }

    pub fn folder(_pid: u32) -> Option<std::path::PathBuf> {
        None
    }

    pub fn front_group(_pid: u32) -> Option<u32> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busy_is_the_share_not_idle() {
        assert_eq!(busy((1000, 800), (1100, 850)), Some(50.0));
        assert_eq!(busy((1000, 800), (1000, 800)), None);
        assert_eq!(busy((1000, 800), (900, 700)), None);
    }

    #[test]
    fn this_system_answers() {
        if cfg!(any(target_os = "linux", target_os = "freebsd")) {
            let m = memory().unwrap();
            assert!(m.total > 0 && m.available > 0 && m.available <= m.total, "{m:?}");
            assert!(uptime().unwrap() > 0);
            let (total, idle) = cpu_ticks().unwrap();
            assert!(total > 0 && idle <= total);
            let me = process(std::process::id()).unwrap();
            assert_eq!(me.ppid, std::os::unix::process::parent_id());
            assert!(me.exe.is_some_and(|e| e.is_file()));
            assert!(processes().iter().any(|p| p.pid == std::process::id()));
            assert!(cpu_model().is_some() && host_name().is_some() && kernel_release().is_some());
            assert_eq!(folder(std::process::id()), std::env::current_dir().ok());
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reads_procs_files() {
        assert_eq!(
            imp::parse_stat(
                "cpu  10 0 5 80 5 0 0 0 0 0
cpu0 1 2 3 4
"
            ),
            Some((100, 85))
        );
        assert_eq!(
            imp::parse_stat(
                "intr 1 2 3
"
            ),
            None
        );
        let m = imp::parse_meminfo(
            "MemTotal:       16000 kB
MemFree:         1000 kB
MemAvailable:    8000 kB
SwapTotal:       2000 kB
SwapFree:        1500 kB
",
        )
        .unwrap();
        assert_eq!((m.total, m.available, m.swap_total, m.swap_free, m.used()), (16000 * 1024, 8000 * 1024, 2000 * 1024, 1500 * 1024, 8000 * 1024));
    }
}
