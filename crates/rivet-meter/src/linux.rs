//! Reading /proc and /sys. Each file's parser is a function of its text, so the tests can feed
//! it what a kernel writes.

use std::collections::HashMap;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use std::sync::Arc;

use crate::{Battery, Device, Disk, Flow, Gpu, Known, Meter, Open, Reading, Sensor, SensorKind, State, Task, Want, rate};

/// How long temperatures and fans read once are kept.
const SENSORS_EVERY: std::time::Duration = std::time::Duration::from_secs(10);

fn read(path: impl AsRef<Path>) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

fn read_trim(path: impl AsRef<Path>) -> Option<String> {
    read(path).map(|s| s.trim().to_string())
}

fn number<T: std::str::FromStr>(path: impl AsRef<Path>) -> Option<T> {
    read_trim(path)?.parse().ok()
}

impl Meter {
    pub(crate) fn platform(&mut self, r: &mut Reading, want: Want, spent: Option<u64>, secs: Option<f64>) {
        let stat = read("/proc/stat").unwrap_or_default();
        let cores = cores(&stat);
        r.cores = cores.iter().enumerate().map(|(i, now)| self.cores.get(i).and_then(|before| rivet_xdg::system::busy(*before, *now)).unwrap_or(0.0)).collect();
        r.mhz = (0..cores.len()).map(|i| number::<u64>(format!("/sys/devices/system/cpu/cpu{i}/cpufreq/scaling_cur_freq")).map_or(0, |k| (k / 1000) as u32)).collect();
        self.cores = cores;
        r.load = read("/proc/loadavg").map(|t| loadavg(&t)).unwrap_or_default();
        let disks = read("/proc/diskstats").map(|t| diskstats(&t, |name| Path::new("/sys/block").join(name).join("device").exists())).unwrap_or_default();
        (r.disk, r.disk_devices) = flows(&mut self.disks, disks, secs, |_| false);
        let nets = read("/proc/net/dev").map(|t| netdev(&t, |name| Path::new("/sys/class/net").join(name).join("device").exists())).unwrap_or_default();
        (r.net, r.interfaces) = flows(&mut self.nets, nets, secs, |name| Path::new("/sys/class/net").join(name).join("wireless").exists());
        r.battery = battery();
        if want.tasks {
            r.tasks = self.tasks(spent, secs);
        }
        if want.disks {
            r.disks = read("/proc/self/mounts").map(|t| mounts(&t)).unwrap_or_default().into_iter().filter_map(|(device, mount, kind)| space(device, mount, kind)).collect();
        }
        if want.sensors {
            // Some chips take a while to answer (an NVMe disk asks its controller, ~20 ms a
            // reading), so temperatures are read again every 10 seconds at most.
            let stale = self.sensors_at.is_none_or(|at| at.elapsed() >= SENSORS_EVERY);
            if stale {
                self.sensors = sensors();
                self.sensors_at = Some(std::time::Instant::now());
            }
            r.sensors = self.sensors.clone();
        }
        if want.gpus {
            r.gpus = gpus();
        }
    }

    fn tasks(&mut self, spent: Option<u64>, secs: Option<f64>) -> Vec<Task> {
        let Ok(dir) = std::fs::read_dir("/proc") else { return Vec::new() };
        // SAFETY: sysconf only reads.
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(4096) as u64;
        // SAFETY: as above.
        let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as u64;
        let mut ticks: HashMap<(u32, u64), (crate::Spent, Arc<Known>)> = HashMap::with_capacity(self.ticks.len());
        let mut out = Vec::new();
        for e in dir.flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
            let base = e.path();
            let Some(st) = read(base.join("stat")).and_then(|t| pid_stat(&t)) else { continue };
            // Kernel threads: the kernel's own work, nothing a person started or can end.
            if pid == 2 || st.ppid == 2 {
                continue;
            }
            let used = st.utime + st.stime;
            let key = (pid, st.start);
            let bytes = read(base.join("io")).and_then(|t| pid_io(&t));
            let before = self.ticks.get(&key);
            let cpu = match (before, spent) {
                (Some(((b, _), _)), Some(all)) if all > 0 => (100.0 * used.saturating_sub(*b) as f64 / all as f64).min(100.0) as f32,
                _ => 0.0,
            };
            let io = rate(before.and_then(|((_, b), _)| *b), bytes, secs);
            // A process seen before keeps what was read about it; a new one is read once.
            let known = match before {
                Some((_, k)) => k.clone(),
                None => {
                    let uid = e.metadata().map(|m| m.uid()).unwrap_or(0);
                    let command = std::fs::read(base.join("cmdline")).map(|b| cmdline(&b)).unwrap_or_default();
                    let name = read(base.join("comm")).map(|n| n.trim_end().to_string()).unwrap_or(st.name);
                    let (app, flatpak) = read(base.join("cgroup")).map(|t| app_of(&t)).unwrap_or_default();
                    Arc::new(Known { name, command, uid, user: self.user(uid), app, flatpak })
                }
            };
            ticks.insert(key, ((used, bytes), known.clone()));
            let memory = read(base.join("statm")).and_then(|t| statm(&t)).map_or(0, |pages| pages * page);
            let k = &*known;
            out.push(Task { pid, ppid: st.ppid, name: k.name.clone(), command: k.command.clone(), uid: k.uid, user: k.user.clone(), state: st.state, cpu, memory, io, threads: st.threads, nice: st.nice, started: st.start / hz, app: k.app.clone(), flatpak: k.flatpak });
        }
        self.ticks = ticks;
        out
    }
}

/// Each device's rate against the last counters, and all of them together; the counters are
/// kept for the next reading.
fn flows(last: &mut HashMap<String, (u64, u64)>, now: Vec<(String, u64, u64)>, secs: Option<f64>, wireless: impl Fn(&str) -> bool) -> (Flow, Vec<Device>) {
    let mut total = Flow::default();
    let mut devices = Vec::with_capacity(now.len());
    let mut next = HashMap::with_capacity(now.len());
    for (name, a, b) in now {
        let flow = rate(last.get(&name).copied(), Some((a, b)), secs);
        total.inward += flow.inward;
        total.outward += flow.outward;
        devices.push(Device { wireless: wireless(&name), name: name.clone(), flow });
        next.insert(name, (a, b));
    }
    *last = next;
    (total, devices)
}

/// Each core's ticks (all, idle) from /proc/stat's `cpuN` lines.
pub(crate) fn cores(stat: &str) -> Vec<(u64, u64)> {
    stat.lines()
        .filter(|l| l.starts_with("cpu") && l.as_bytes().get(3).is_some_and(u8::is_ascii_digit))
        .filter_map(|l| {
            let v: Vec<u64> = l.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
            (v.len() >= 4).then(|| (v.iter().sum(), v[3] + v.get(4).copied().unwrap_or(0)))
        })
        .collect()
}

pub(crate) fn loadavg(text: &str) -> [f32; 3] {
    let mut f = text.split_whitespace().map(|x| x.parse::<f32>().unwrap_or(0.0));
    [f.next().unwrap_or(0.0), f.next().unwrap_or(0.0), f.next().unwrap_or(0.0)]
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct PidStat {
    pub name: String,
    pub state: State,
    pub ppid: u32,
    pub utime: u64,
    pub stime: u64,
    pub nice: i32,
    pub threads: u32,
    /// Clock ticks after boot.
    pub start: u64,
}

/// /proc/PID/stat. The name sits in parentheses and may hold spaces and parentheses, so the
/// fields are read after the last one.
pub(crate) fn pid_stat(text: &str) -> Option<PidStat> {
    let open = text.find('(')?;
    let close = text.rfind(')')?;
    let name = text.get(open + 1..close)?.to_string();
    let f: Vec<&str> = text.get(close + 1..)?.split_whitespace().collect();
    let n = |i: usize| f.get(i).and_then(|x| x.parse::<u64>().ok());
    let nice = f.get(16).and_then(|x| x.parse::<i32>().ok()).unwrap_or(0);
    Some(PidStat { name, state: State::from_letter(f.first()?.chars().next()?), ppid: n(1)? as u32, utime: n(11)?, stime: n(12)?, nice, threads: n(17).unwrap_or(1) as u32, start: n(19).unwrap_or(0) })
}

/// Bytes read from and written to disks, from /proc/PID/io.
pub(crate) fn pid_io(text: &str) -> Option<(u64, u64)> {
    let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.trim().parse::<u64>().ok());
    Some((get("read_bytes:")?, get("write_bytes:")?))
}

/// The pages a process holds of its own, from /proc/PID/statm: resident less shared.
pub(crate) fn statm(text: &str) -> Option<u64> {
    let mut f = text.split_whitespace().skip(1).map(|x| x.parse::<u64>().ok());
    let (resident, shared) = (f.next()??, f.next()??);
    Some(resident.saturating_sub(shared))
}

/// /proc/PID/cmdline: arguments ended by NULs. Empty for a kernel thread or a zombie.
pub(crate) fn cmdline(bytes: &[u8]) -> String {
    bytes.split(|b| *b == 0).filter(|a| !a.is_empty()).map(|a| String::from_utf8_lossy(a)).collect::<Vec<_>>().join(" ")
}

/// The app a process belongs to, from /proc/PID/cgroup: systemd puts what a launcher starts in
/// `app-LAUNCHER-NAME-ID.scope` (or `app-LAUNCHER-NAME@ID.service`), and Flatpak's in
/// `app-flatpak-ID-NUMBER.scope`. Gives the name and whether it's a Flatpak.
pub(crate) fn app_of(text: &str) -> (String, bool) {
    let Some(unit) = text.lines().filter_map(|l| l.rsplit('/').next()).find(|u| u.starts_with("app-")) else { return (String::new(), false) };
    let unit = unit.replace("\\x2d", "-");
    let unit = unit.trim_end_matches(".scope").trim_end_matches(".service");
    let unit = unit.split('@').next().unwrap_or(unit);
    let rest = &unit[4..];
    if let Some(id) = rest.strip_prefix("flatpak-") {
        let id = id.rsplit_once('-').filter(|(_, n)| n.chars().all(|c| c.is_ascii_digit())).map_or(id, |(a, _)| a);
        return (id.to_string(), true);
    }
    // LAUNCHER-NAME-ID: drop the launcher and a trailing number or random id.
    let Some((_, name)) = rest.split_once('-') else { return (String::new(), false) };
    let name = match name.rsplit_once('-') {
        Some((a, id)) if id.len() >= 2 && id.chars().all(|c| c.is_ascii_hexdigit()) => a,
        _ => name,
    };
    (name.to_string(), false)
}

/// Sectors read and written by the disks `disk` says are whole disks, from /proc/diskstats,
/// as bytes (a sector there is always 512 bytes).
pub(crate) fn diskstats(text: &str, disk: impl Fn(&str) -> bool) -> Vec<(String, u64, u64)> {
    let mut out = Vec::new();
    for l in text.lines() {
        let f: Vec<&str> = l.split_whitespace().collect();
        let (Some(name), Some(read), Some(written)) = (f.get(2), f.get(5).and_then(|x| x.parse::<u64>().ok()), f.get(9).and_then(|x| x.parse::<u64>().ok())) else { continue };
        if disk(name) {
            out.push((name.to_string(), read * 512, written * 512));
        }
    }
    out
}

/// Bytes received and sent by the interfaces `real` says are hardware, from /proc/net/dev.
pub(crate) fn netdev(text: &str, real: impl Fn(&str) -> bool) -> Vec<(String, u64, u64)> {
    let mut out = Vec::new();
    for l in text.lines().skip(2) {
        let Some((name, rest)) = l.split_once(':') else { continue };
        let name = name.trim();
        let f: Vec<u64> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if name != "lo" && f.len() >= 9 && real(name) {
            out.push((name.to_string(), f[0], f[8]));
        }
    }
    out
}

/// The mounted disks in /proc/self/mounts: each device once, at its shortest mount point
/// (btrfs mounts one device at several), loop devices (snaps, AppImages) left out.
pub(crate) fn mounts(text: &str) -> Vec<(String, PathBuf, String)> {
    let mut out: Vec<(String, PathBuf, String)> = Vec::new();
    for l in text.lines() {
        let f: Vec<&str> = l.split_whitespace().collect();
        let (Some(dev), Some(at), Some(kind)) = (f.first(), f.get(1), f.get(2)) else { continue };
        if !dev.starts_with("/dev/") || dev.starts_with("/dev/loop") {
            continue;
        }
        let at = PathBuf::from(unescape(at));
        match out.iter_mut().find(|(d, _, _)| d == dev) {
            Some(seen) if at.as_os_str().len() < seen.1.as_os_str().len() => seen.1 = at,
            Some(_) => {}
            None => out.push((dev.to_string(), at, kind.to_string())),
        }
    }
    out
}

/// A mount point as the kernel writes it, with \040 for a space.
fn unescape(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 3 < b.len() && b[i + 1..i + 4].iter().all(|c| (b'0'..=b'7').contains(c)) {
            out.push((b[i + 1] - b'0') * 64 + (b[i + 2] - b'0') * 8 + (b[i + 3] - b'0'));
            i += 4;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn space(device: String, mount: PathBuf, kind: String) -> Option<Disk> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(mount.as_os_str().as_bytes()).ok()?;
    // SAFETY: statvfs is plain data the call fills in.
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: c is a NUL-terminated path and s a valid statvfs.
    if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 {
        return None;
    }
    let block = s.f_frsize as u64;
    let total = s.f_blocks as u64 * block;
    (total > 0).then(|| Disk { device, mount, kind, total, free: s.f_bavail as u64 * block })
}

/// The first system battery in /sys/class/power_supply (not a mouse's or a keyboard's).
pub(crate) fn battery() -> Option<Battery> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir("/sys/class/power_supply").ok()?.flatten().map(|e| e.path()).collect();
    dirs.sort();
    dirs.iter().find_map(|p| battery_in(p))
}

fn battery_in(p: &Path) -> Option<Battery> {
    if read_trim(p.join("type")).as_deref() != Some("Battery") || read_trim(p.join("scope")).as_deref() == Some("Device") {
        return None;
    }
    let percent: u32 = number(p.join("capacity"))?;
    let charging = matches!(read_trim(p.join("status")).as_deref(), Some("Charging" | "Full"));
    let watts = number::<f64>(p.join("power_now")).or_else(|| Some(number::<f64>(p.join("current_now"))? * number::<f64>(p.join("voltage_now"))? / 1e6)).map(|uw| (uw / 1e6) as f32).filter(|w| *w > 0.0);
    Some(Battery { percent: percent.min(100), charging, watts })
}

/// Temperatures and fans from /sys/class/hwmon, in the kernel's order.
fn sensors() -> Vec<Sensor> {
    let Ok(dir) = std::fs::read_dir("/sys/class/hwmon") else { return Vec::new() };
    let mut chips: Vec<PathBuf> = dir.flatten().map(|e| e.path()).collect();
    chips.sort_by_key(|p| p.file_name().and_then(|n| n.to_str()).and_then(|n| n.trim_start_matches("hwmon").parse::<u32>().ok()).unwrap_or(u32::MAX));
    let mut out = Vec::new();
    for chip in chips {
        let name = read_trim(chip.join("name")).unwrap_or_default();
        let Ok(files) = std::fs::read_dir(&chip) else { continue };
        let mut inputs: Vec<String> = files.flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|f| f.ends_with("_input") && (f.starts_with("temp") || f.starts_with("fan"))).collect();
        inputs.sort_by_key(|f| (f.starts_with("fan"), f.trim_start_matches(|c: char| c.is_ascii_alphabetic()).trim_end_matches("_input").parse::<u32>().unwrap_or(0)));
        for f in inputs {
            let stem = f.trim_end_matches("_input");
            let Some(raw) = number::<f64>(chip.join(&f)) else { continue };
            let kind = if stem.starts_with("fan") { SensorKind::Fan } else { SensorKind::Temperature };
            let value = if kind == SensorKind::Fan { raw as f32 } else { (raw / 1000.0) as f32 };
            let label = read_trim(chip.join(format!("{stem}_label"))).unwrap_or_else(|| stem.to_string());
            out.push(Sensor { chip: name.clone(), label, kind, value });
        }
    }
    out
}

/// Graphics cards: AMD's and Intel's in /sys/class/drm, NVIDIA's through nvidia-smi.
fn gpus() -> Vec<Gpu> {
    let mut out = Vec::new();
    if let Ok(dir) = std::fs::read_dir("/sys/class/drm") {
        let mut cards: Vec<PathBuf> = dir.flatten().map(|e| e.path()).filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("card") && !n.contains('-'))).collect();
        cards.sort();
        for card in cards {
            let dev = card.join("device");
            let vendor = read_trim(dev.join("vendor")).unwrap_or_default();
            let name = match vendor.as_str() {
                "0x1002" => "AMD graphics",
                "0x8086" => "Intel graphics",
                _ => continue,
            };
            let temperature = std::fs::read_dir(dev.join("hwmon")).ok().and_then(|d| d.flatten().find_map(|h| number::<f64>(h.path().join("temp1_input")))).map(|m| (m / 1000.0) as f32);
            out.push(Gpu { name: name.into(), busy: number::<f32>(dev.join("gpu_busy_percent")), vram_used: number(dev.join("mem_info_vram_used")), vram_total: number(dev.join("mem_info_vram_total")), temperature });
        }
    }
    out.extend(nvidia());
    out
}

fn nvidia() -> Vec<Gpu> {
    static HAS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let has = *HAS.get_or_init(|| std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("nvidia-smi").is_file())));
    if !has {
        return Vec::new();
    }
    let Ok(out) = std::process::Command::new("nvidia-smi").args(["--query-gpu=name,utilization.gpu,memory.used,memory.total,temperature.gpu", "--format=csv,noheader,nounits"]).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output() else { return Vec::new() };
    nvidia_csv(&String::from_utf8_lossy(&out.stdout))
}

pub(crate) fn nvidia_csv(text: &str) -> Vec<Gpu> {
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split(',').map(str::trim).collect();
            let num = |i: usize| f.get(i).and_then(|x| x.parse::<f64>().ok());
            Some(Gpu { name: f.first().filter(|n| !n.is_empty())?.to_string(), busy: num(1).map(|v| v as f32), vram_used: num(2).map(|m| (m * 1048576.0) as u64), vram_total: num(3).map(|m| (m * 1048576.0) as u64), temperature: num(4).map(|v| v as f32) })
        })
        .collect()
}

/// What a process has open: /proc/PID/fd's links, with sockets named from /proc/net.
pub(crate) fn open_files(pid: u32) -> Vec<(u32, Open)> {
    let Ok(dir) = std::fs::read_dir(format!("/proc/{pid}/fd")) else { return Vec::new() };
    let mut links: Vec<(u32, PathBuf)> = dir.flatten().filter_map(|e| Some((e.file_name().to_str()?.parse().ok()?, std::fs::read_link(e.path()).ok()?))).collect();
    links.sort_by_key(|(fd, _)| *fd);
    let mut sockets: Option<HashMap<u64, String>> = None;
    links
        .into_iter()
        .map(|(fd, to)| {
            let s = to.to_string_lossy();
            let open = if let Some(inode) = s.strip_prefix("socket:[").and_then(|r| r.strip_suffix(']')).and_then(|i| i.parse::<u64>().ok()) {
                let known = sockets.get_or_insert_with(|| net_sockets(pid));
                Open::Socket(known.get(&inode).cloned().unwrap_or_else(|| "Socket".into()))
            } else if s.starts_with("pipe:") {
                Open::Pipe
            } else if s.starts_with('/') && !s.starts_with("/dev/") {
                Open::File(to)
            } else {
                Open::Other(s.into_owned())
            };
            (fd, open)
        })
        .collect()
}

/// Sockets by inode, from the process's view of /proc/net.
fn net_sockets(pid: u32) -> HashMap<u64, String> {
    let mut out = HashMap::new();
    for (file, kind) in [("tcp", "TCP"), ("tcp6", "TCP"), ("udp", "UDP"), ("udp6", "UDP")] {
        if let Some(t) = read(format!("/proc/{pid}/net/{file}")) {
            out.extend(inet_table(&t, kind));
        }
    }
    if let Some(t) = read(format!("/proc/{pid}/net/unix")) {
        out.extend(unix_table(&t));
    }
    out
}

/// /proc/net/tcp and its kin: each socket's inode and "TCP local → remote" (or "listening").
pub(crate) fn inet_table(text: &str, kind: &str) -> Vec<(u64, String)> {
    text.lines()
        .skip(1)
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            let (local, remote, state, inode) = (addr(f.get(1)?)?, addr(f.get(2)?)?, *f.get(3)?, f.get(9)?.parse::<u64>().ok()?);
            let words = if kind == "TCP" && state == "0A" {
                format!("{kind} {local}, listening")
            } else if remote.ends_with(":0") && kind == "UDP" {
                format!("{kind} {local}")
            } else {
                format!("{kind} {local} → {remote}")
            };
            Some((inode, words))
        })
        .collect()
}

/// An address as the kernel writes it in /proc/net: hex, in the machine's byte order.
fn addr(s: &str) -> Option<String> {
    let (ip, port) = s.split_once(':')?;
    let port = u16::from_str_radix(port, 16).ok()?;
    let bytes: Vec<u8> = (0..ip.len() / 2).map(|i| u8::from_str_radix(&ip[i * 2..i * 2 + 2], 16).ok()).collect::<Option<_>>()?;
    let ip = match bytes.len() {
        4 => std::net::IpAddr::from([bytes[3], bytes[2], bytes[1], bytes[0]]),
        16 => {
            let mut b = [0u8; 16];
            for w in 0..4 {
                for k in 0..4 {
                    b[w * 4 + k] = bytes[w * 4 + 3 - k];
                }
            }
            std::net::IpAddr::from(b)
        }
        _ => return None,
    };
    Some(match ip {
        std::net::IpAddr::V6(v6) => format!("[{v6}]:{port}"),
        v4 => format!("{v4}:{port}"),
    })
}

/// /proc/net/unix: each local socket's inode and its path, when it has one.
pub(crate) fn unix_table(text: &str) -> Vec<(u64, String)> {
    text.lines()
        .skip(1)
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            let inode = f.get(6)?.parse::<u64>().ok()?;
            Some((inode, f.get(7).map_or_else(|| "Local socket".to_string(), |p| format!("Local socket {p}"))))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_each_core_and_the_load() {
        let stat = "cpu  20 0 10 160 10 0 0 0 0 0\ncpu0 10 0 5 80 5 0 0 0 0 0\ncpu1 10 0 5 80 5\nintr 1 2 3\n";
        assert_eq!(cores(stat), vec![(100, 85), (100, 85)]);
        assert_eq!(loadavg("0.52 1.04 0.98 2/1234 5678\n"), [0.52, 1.04, 0.98]);
    }

    #[test]
    fn reads_a_pid_stat_with_a_strange_name() {
        let text = "4242 (Web Content (x)) S 1200 4242 4242 0 -1 4194560 100 0 0 0 350 50 0 0 20 -5 27 0 123456 1000000 2000 18446744073709551615";
        let s = pid_stat(text).unwrap();
        assert_eq!(s, PidStat { name: "Web Content (x)".into(), state: State::Sleeping, ppid: 1200, utime: 350, stime: 50, nice: -5, threads: 27, start: 123456 });
        assert_eq!(pid_stat("4242 nonsense"), None);
    }

    #[test]
    fn reads_memory_io_commands_and_counters() {
        assert_eq!(statm("50000 12000 3000 100 0 9000 0\n"), Some(9000));
        assert_eq!(pid_io("rchar: 5\nwchar: 6\nsyscr: 1\nsyscw: 1\nread_bytes: 4096\nwrite_bytes: 8192\ncancelled_write_bytes: 0\n"), Some((4096, 8192)));
        assert_eq!(cmdline(b"/usr/bin/python3\0-m\0http.server\0"), "/usr/bin/python3 -m http.server");
        assert_eq!(cmdline(b""), "");
        let disks = "   8       0 sda 100 0 2000 0 50 0 4000 0 0 0 0\n   8       1 sda1 90 0 1800 0 40 0 3000 0\n 7 0 loop0 5 0 80 0 0 0 0 0\n";
        assert_eq!(diskstats(disks, |n| n == "sda"), vec![("sda".to_string(), 2000 * 512, 4000 * 512)]);
        let net = "Inter-|   Receive\n face |bytes\n    lo: 999 1 0 0 0 0 0 0 999 1 0 0 0 0 0 0\n  eth0: 5000 10 0 0 0 0 0 0 700 5 0 0 0 0 0 0\nveth1: 1 1 0 0 0 0 0 0 1 1 0 0 0 0 0 0\n";
        assert_eq!(netdev(net, |n| n == "eth0"), vec![("eth0".to_string(), 5000, 700)]);
    }

    #[test]
    fn devices_add_up() {
        let mut last = HashMap::new();
        flows(&mut last, vec![("a".into(), 100, 0), ("b".into(), 0, 50)], Some(1.0), |_| false);
        let (total, each) = flows(&mut last, vec![("a".into(), 300, 0), ("b".into(), 0, 150)], Some(1.0), |n| n == "b");
        assert_eq!(total, Flow { inward: 200, outward: 100 });
        assert!(each[1].wireless && !each[0].wireless);
    }

    #[test]
    fn finds_the_app_from_the_control_group() {
        let flatpak = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-org.mozilla.firefox-81234.scope\n";
        assert_eq!(app_of(flatpak), ("org.mozilla.firefox".to_string(), true));
        let launched = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/app-niri-rivet\\x2dfiles-4021.scope\n";
        assert_eq!(app_of(launched), ("rivet-files".to_string(), false));
        let service = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/app-gnome-org.gnome.Terminal@a1b2c3.service\n";
        assert_eq!(app_of(service), ("org.gnome.Terminal".to_string(), false));
        assert_eq!(app_of("0::/system.slice/sshd.service\n"), (String::new(), false));
    }

    #[test]
    fn each_disk_once() {
        let text = "/dev/nvme0n1p2 /home btrfs rw 0 0\n/dev/nvme0n1p2 / btrfs rw 0 0\nproc /proc proc rw 0 0\n/dev/loop3 /snap/x squashfs ro 0 0\n/dev/sdb1 /run/media/USB\\040Stick vfat rw 0 0\n";
        assert_eq!(mounts(text), vec![("/dev/nvme0n1p2".into(), PathBuf::from("/"), "btrfs".into()), ("/dev/sdb1".into(), PathBuf::from("/run/media/USB Stick"), "vfat".into())]);
    }

    #[test]
    fn reads_nvidia_smi_and_sockets() {
        let g = nvidia_csv("NVIDIA GeForce RTX 4070, 37, 2048, 12282, 54\n");
        assert_eq!(g, vec![Gpu { name: "NVIDIA GeForce RTX 4070".into(), busy: Some(37.0), vram_used: Some(2048 * 1048576), vram_total: Some(12282 * 1048576), temperature: Some(54.0) }]);
        let tcp = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n   0: 0100007F:1E26 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 41234 1\n   1: 0100007F:1E26 0200000A:C822 01 00000000:00000000 00:00000000 00000000  1000        0 41299 1\n";
        assert_eq!(inet_table(tcp, "TCP"), vec![(41234, "TCP 127.0.0.1:7718, listening".to_string()), (41299, "TCP 127.0.0.1:7718 → 10.0.0.2:51234".to_string())]);
        let unix = "Num       RefCount Protocol Flags    Type St Inode Path\n0000000000000000: 00000002 00000000 00010000 0001 01 23456 /run/user/1000/bus\n0000000000000000: 00000003 00000000 00000000 0001 03 23457\n";
        assert_eq!(unix_table(unix), vec![(23456, "Local socket /run/user/1000/bus".to_string()), (23457, "Local socket".to_string())]);
    }

    #[test]
    fn lists_its_own_open_files() {
        let f = std::fs::File::open("/proc/self/status").unwrap();
        let open = open_files(std::process::id());
        assert!(open.iter().any(|(_, o)| matches!(o, Open::File(p) if p.ends_with("status"))), "{open:?}");
        drop(f);
    }
}
