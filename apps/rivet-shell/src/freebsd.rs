//! FreeBSD's halves of what Linux reads from /sys and asks systemd for: the battery (ACPI's
//! sysctls), the network (the interfaces, and `ifconfig` for the Wi-Fi network's name), the
//! volume (the base system's OSS mixer, where PipeWire's wpctl isn't installed), the screen's
//! brightness (backlight(4)) and leaving: suspend with zzz, restart and shut down with shutdown,
//! offered only where this person may run them (the operator group). What isn't here stays
//! hidden.

use std::ffi::{CStr, CString};
use std::time::{Duration, Instant};

use crate::config::Settings;
use crate::sys::{Net, Power};

/// A sysctl that holds an int.
fn int(name: &str) -> Option<i32> {
    let c = CString::new(name).ok()?;
    let mut v: libc::c_int = 0;
    let mut len = std::mem::size_of::<libc::c_int>();
    // SAFETY: v holds len bytes.
    (unsafe { libc::sysctlbyname(c.as_ptr(), (&mut v as *mut libc::c_int).cast(), &mut len, std::ptr::null(), 0) } == 0 && len == std::mem::size_of::<libc::c_int>()).then_some(v)
}

/// A sysctl that holds a string.
fn text(name: &str) -> Option<String> {
    let c = CString::new(name).ok()?;
    let mut buf = [0u8; 256];
    let mut len = buf.len();
    // SAFETY: buf holds len bytes.
    if unsafe { libc::sysctlbyname(c.as_ptr(), buf.as_mut_ptr().cast(), &mut len, std::ptr::null(), 0) } != 0 {
        return None;
    }
    Some(String::from_utf8_lossy(buf[..len.min(buf.len())].split(|b| *b == 0).next()?).into_owned())
}

/// The battery's charge and whether it's charging (or full on the charger), as Linux's
/// /sys/class/power_supply says.
pub fn battery() -> Option<(u32, bool)> {
    if int("hw.acpi.battery.units")? < 1 {
        return None;
    }
    let life = int("hw.acpi.battery.life")?;
    // ACPI's battery state: bit 0 discharging, bit 1 charging.
    let state = int("hw.acpi.battery.state").unwrap_or(0);
    let ac = int("hw.acpi.acline") == Some(1);
    (0..=100).contains(&life).then_some((life as u32, state & 2 != 0 || (ac && state & 1 == 0)))
}

/// Interfaces that aren't a network the person joined: the loopback, tunnels, bridges and the
/// ones jails and virtual machines get.
fn skipped(name: &str) -> bool {
    ["lo", "tun", "tap", "bridge", "epair", "vm-", "pflog", "pfsync", "enc", "wg", "zt", "gif", "stf", "ipfw"].iter().any(|p| name.starts_with(p))
}

/// The interfaces that are up with an address.
fn connected() -> Vec<String> {
    let mut first: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: getifaddrs fills first with a list freed below.
    if unsafe { libc::getifaddrs(&mut first) } != 0 {
        return Vec::new();
    }
    let mut out: Vec<String> = Vec::new();
    let mut at = first;
    while !at.is_null() {
        // SAFETY: at is a node of the list getifaddrs made.
        let a = unsafe { &*at };
        at = a.ifa_next;
        let up = libc::IFF_UP as libc::c_uint | libc::IFF_RUNNING as libc::c_uint;
        if a.ifa_addr.is_null() || a.ifa_flags & up != up || a.ifa_flags & libc::IFF_LOOPBACK as libc::c_uint != 0 {
            continue;
        }
        // SAFETY: ifa_addr is a sockaddr.
        let family = unsafe { (*a.ifa_addr).sa_family } as libc::c_int;
        if family != libc::AF_INET && family != libc::AF_INET6 {
            continue;
        }
        if family == libc::AF_INET6 {
            // SAFETY: an AF_INET6 address is a sockaddr_in6.
            let six = unsafe { &*(a.ifa_addr as *const libc::sockaddr_in6) };
            let b = six.sin6_addr.s6_addr;
            if b[0] == 0xfe && b[1] & 0xc0 == 0x80 {
                continue;
            }
        }
        // SAFETY: ifa_name is a NUL-terminated name.
        let name = unsafe { CStr::from_ptr(a.ifa_name) }.to_string_lossy().into_owned();
        if !skipped(&name) && !out.contains(&name) {
            out.push(name);
        }
    }
    // SAFETY: first came from getifaddrs.
    unsafe { libc::freeifaddrs(first) };
    out
}

pub fn network() -> Net {
    let up = connected();
    // FreeBSD's Wi-Fi interfaces are wlan0, wlan1… over the card's own.
    if let Some(w) = up.iter().find(|n| n.starts_with("wlan")) {
        let shown = crate::sys::output("ifconfig", &[w]).unwrap_or_default();
        return Net::Wifi(ssid(&shown).unwrap_or_default());
    }
    if up.is_empty() { Net::None } else { Net::Wired }
}

/// The network's name in `ifconfig wlan0`: `ssid Home channel 6 …` or `ssid "Two words" …`.
pub fn ssid(ifconfig: &str) -> Option<String> {
    let rest = ifconfig.lines().find_map(|l| l.trim_start().strip_prefix("ssid "))?;
    let name = match rest.strip_prefix('"') {
        Some(q) => q.split('"').next()?,
        None => rest.split_whitespace().next()?,
    };
    (!name.is_empty()).then(|| name.to_string())
}

/// The OSS mixer's device for the speakers or the microphone.
fn mixer_dev(mic: bool) -> &'static str {
    if mic { "mic" } else { "vol" }
}

/// The volume and mute, from `mixer vol.volume vol.mute` (FreeBSD 14's mixer).
pub fn volume(mic: bool) -> Option<(u32, bool)> {
    let d = mixer_dev(mic);
    parse_mixer(&crate::sys::output("mixer", &[&format!("{d}.volume"), &format!("{d}.mute")])?, d)
}

/// `vol.volume=0.75:0.75` and `vol.mute=0`, one to a line.
pub fn parse_mixer(t: &str, dev: &str) -> Option<(u32, bool)> {
    let get = |k: &str| t.lines().find_map(|l| l.trim().strip_prefix(&format!("{dev}.{k}=")).map(str::to_string));
    let level = get("volume")?;
    let parts: Vec<f32> = level.split(':').filter_map(|v| v.trim().parse().ok()).collect();
    let v = parts.iter().copied().fold(None, |m: Option<f32>, x| Some(m.map_or(x, |m| m.max(x))))?;
    Some(((v * 100.0).round() as u32, get("mute").is_some_and(|m| m.trim() == "1")))
}

pub fn change_volume(up: bool) {
    crate::sys::spawn("mixer", &[if up { "vol.volume=+0.05" } else { "vol.volume=-0.05" }]);
}

pub fn set_volume(pct: u32) {
    crate::sys::spawn("mixer", &[&format!("vol.volume={:.2}", pct.min(100) as f32 / 100.0)]);
}

pub fn toggle_mute(mic: bool) {
    crate::sys::spawn("mixer", &[&format!("{}.mute=^", mixer_dev(mic))]);
}

/// backlight(4)'s ioctls and what they carry (sys/backlight.h).
#[repr(C)]
struct BacklightProps {
    brightness: u32,
    nlevels: u32,
    levels: [u32; 100],
}

const fn iowr(group: u8, num: u8, size: usize) -> libc::c_ulong {
    (0xc000_0000 | ((size as libc::c_ulong & 0x1fff) << 16) | ((group as libc::c_ulong) << 8) | num as libc::c_ulong) as libc::c_ulong
}
const BACKLIGHT_GET: libc::c_ulong = iowr(b'G', 0, std::mem::size_of::<BacklightProps>());
const BACKLIGHT_SET: libc::c_ulong = iowr(b'G', 1, std::mem::size_of::<BacklightProps>());

fn backlight(set: Option<u32>) -> Option<u32> {
    use std::os::fd::AsRawFd;
    let f = std::fs::OpenOptions::new().read(true).write(true).open("/dev/backlight/backlight0").ok()?;
    // SAFETY: plain numbers.
    let mut p: BacklightProps = unsafe { std::mem::zeroed() };
    // SAFETY: p is the struct this ioctl reads and writes.
    if unsafe { libc::ioctl(f.as_raw_fd(), BACKLIGHT_GET, &mut p as *mut BacklightProps) } != 0 {
        return None;
    }
    if let Some(pct) = set {
        p.brightness = pct.min(100);
        // SAFETY: as above.
        if unsafe { libc::ioctl(f.as_raw_fd(), BACKLIGHT_SET, &mut p as *mut BacklightProps) } != 0 {
            return None;
        }
    }
    Some(p.brightness.min(100))
}

/// The panel's brightness in percent, where this person may change it.
pub fn brightness() -> Option<u32> {
    backlight(None)
}

pub fn set_brightness(pct: u32) {
    std::thread::spawn(move || backlight(Some(pct.clamp(1, 100))));
}

pub fn change_brightness(up: bool) {
    std::thread::spawn(move || {
        let now = backlight(None)?;
        backlight(Some(if up { now + 5 } else { now.saturating_sub(5) }.clamp(1, 100)))
    });
}

fn may(path: &str, mode: libc::c_int) -> bool {
    let Ok(c) = CString::new(path) else { return false };
    // SAFETY: a path to check.
    unsafe { libc::access(c.as_ptr(), mode) == 0 }
}

/// What the power menu may offer, looked at every half minute (a group may change).
pub fn offers(p: Power, s: &Settings) -> bool {
    static SEEN: std::sync::Mutex<Option<(Instant, [bool; 3])>> = std::sync::Mutex::new(None);
    let look = || {
        // shutdown is setuid root, run by the operator group; /dev/acpi is that group's too.
        let suspend = may("/dev/acpi", libc::W_OK) && may("/usr/sbin/zzz", libc::X_OK) && text("hw.acpi.supported_sleep_state").is_some_and(|t| t.split_whitespace().any(|s| s == "S3"));
        [crate::auth::usable(), suspend, may("/sbin/shutdown", libc::X_OK)]
    };
    let [lock, suspend, shutdown] = {
        let mut g = SEEN.lock().unwrap_or_else(|e| e.into_inner());
        match *g {
            Some((at, v)) if at.elapsed() < Duration::from_secs(30) => v,
            _ => {
                let v = look();
                *g = Some((Instant::now(), v));
                v
            }
        }
    };
    match p {
        Power::Lock => lock || !s.lock_cmd.trim().is_empty(),
        Power::Suspend => suspend,
        Power::LogOut => true,
        Power::Restart | Power::ShutDown => shutdown,
    }
}

pub fn suspend() {
    crate::sys::spawn("/usr/sbin/zzz", &[]);
}

pub fn restart() {
    crate::sys::spawn("/sbin/shutdown", &["-r", "now"]);
}

pub fn shut_down() {
    crate::sys::spawn("/sbin/shutdown", &["-p", "now"]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_mixer() {
        assert_eq!(parse_mixer("vol.volume=0.75:0.70\nvol.mute=0\n", "vol"), Some((75, false)));
        assert_eq!(parse_mixer("mic.volume=0.50:0.50\nmic.mute=1\n", "mic"), Some((50, true)));
        assert_eq!(parse_mixer("mixer: no mixers\n", "vol"), None);
    }

    #[test]
    fn reads_the_network_name() {
        assert_eq!(ssid("wlan0: flags=8843<UP>\n\tssid Home channel 6 (2437 MHz 11g) bssid 00:11\n").as_deref(), Some("Home"));
        assert_eq!(ssid("\tssid \"Cafe Wifi\" channel 1 (2412 MHz 11g)\n").as_deref(), Some("Cafe Wifi"));
        assert_eq!(ssid("\tssid \"\" channel 1\n"), None);
        assert_eq!(ssid("em0: flags=8843<UP>\n"), None);
    }

    #[test]
    fn skips_tunnels_and_jails() {
        assert!(skipped("lo0") && skipped("tun0") && skipped("epair0b") && skipped("bridge0"));
        assert!(!skipped("em0") && !skipped("wlan0") && !skipped("re0"));
    }

    /// This computer's own readings, where it has them (the FreeBSD workflow loads snd_dummy, so
    /// the mixer has a device).
    #[test]
    fn reads_this_computer() {
        let up = connected();
        eprintln!("up: {up:?}, network: {:?}, battery: {:?}, volume: {:?}, brightness: {:?}", network(), battery(), volume(false), brightness());
        assert!(!up.iter().any(|n| n.starts_with("lo")));
        assert_eq!(network() == Net::None, up.is_empty());
        if crate::sys::output("mixer", &["vol.volume"]).is_some() {
            assert!(volume(false).is_some(), "the mixer answers, so the volume reads");
        }
        if let Some((pct, _)) = battery() {
            assert!(pct <= 100);
        }
    }

    #[test]
    fn backlight_ioctls_are_freebsds() {
        // _IOWR('G', 0, struct backlight_props): 408 bytes.
        assert_eq!(BACKLIGHT_GET, 0xc198_4700);
        assert_eq!(BACKLIGHT_SET, 0xc198_4701);
    }
}
