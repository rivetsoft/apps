//! The drives on this computer, read from UDisks over D-Bus, or from lsblk (to look at only) where
//! UDisks isn't running; and which of them may be written to or formatted.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use zbus::zvariant::{OwnedObjectPath, OwnedValue};

pub const SERVICE: &str = "org.freedesktop.UDisks2";

/// The variable that offers loop devices as targets, for testing against a file (docs/disks.md).
pub const LOOP_VAR: &str = "RIVET_DISKJOCKEY_LOOP";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Disk {
    /// The UDisks object of the whole device, "" when lsblk listed it.
    pub object: String,
    /// The UDisks object of the drive behind it, "" when there is none (a loop device).
    pub drive: String,
    pub device: PathBuf,
    /// Vendor and model.
    pub name: String,
    pub serial: String,
    pub size: u64,
    /// "usb", "sdio", "sata", "nvme", "loop" or "".
    pub bus: String,
    pub removable: bool,
    pub optical: bool,
    pub read_only: bool,
    pub ejectable: bool,
    pub can_power_off: bool,
    pub health: Option<Health>,
    /// "gpt", "dos" or "" for none.
    pub table: String,
    pub volumes: Vec<Volume>,
    /// Holds the running system: its root, home or swap.
    pub system: bool,
}

/// A partition, or the whole device when a filesystem sits straight on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Volume {
    pub object: String,
    pub device: PathBuf,
    /// The partition's number, 0 for the whole device.
    pub number: u32,
    pub size: u64,
    /// "ext4", "vfat", "exfat", "ntfs", "crypto_LUKS"… or "" for none.
    pub fs: String,
    pub label: String,
    /// Where it, or a volume opened from it, is mounted.
    pub mounts: Vec<PathBuf>,
    pub used: Option<u64>,
    pub swap: bool,
    /// Something is built on it: an unlocked volume, LVM or RAID.
    pub held: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Health {
    pub failing: bool,
    pub celsius: Option<i32>,
    pub hours: Option<u64>,
    pub bad_sectors: Option<i64>,
}

/// Why a disk is never written to or formatted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    System,
    Internal,
    Optical,
    ReadOnly,
    Empty,
    /// An unlocked volume, LVM or RAID sits on it.
    InUse,
}

impl Disk {
    pub fn is_loop(&self) -> bool {
        self.bus == "loop"
    }

    /// Plugs in from outside: USB, a memory card, or removable media.
    pub fn portable(&self) -> bool {
        matches!(self.bus.as_str(), "usb" | "sdio") || self.removable
    }

    /// The reason this disk may not be erased, if there is one. `loops` offers loop devices.
    pub fn refusal(&self, loops: bool) -> Option<Refusal> {
        if self.system {
            Some(Refusal::System)
        } else if self.optical {
            Some(Refusal::Optical)
        } else if !(self.portable() || (loops && self.is_loop())) {
            Some(Refusal::Internal)
        } else if self.size == 0 {
            Some(Refusal::Empty)
        } else if self.read_only {
            Some(Refusal::ReadOnly)
        } else if self.volumes.iter().any(|v| v.held) {
            Some(Refusal::InUse)
        } else {
            None
        }
    }

    pub fn mounted(&self) -> impl Iterator<Item = &Volume> {
        self.volumes.iter().filter(|v| !v.mounts.is_empty())
    }
}

/// Whether loop devices are offered as targets in this run.
pub fn loops() -> bool {
    std::env::var_os(LOOP_VAR).is_some_and(|v| v == "1")
}

/// Whether something mounted at `at` belongs to the running system.
pub fn system_mount(at: &Path, home: Option<&Path>) -> bool {
    at == Path::new("/") || ["/boot", "/efi", "/home", "/usr", "/var", "/etc", "/opt", "/srv", "/root", "/nix"].iter().any(|d| at.starts_with(d)) || home.is_some_and(|h| h.starts_with(at))
}

/// What the kernel says is using each block device, by its name ("sda1", "dm-0").
#[derive(Default, Debug)]
pub struct InUse {
    mounts: HashMap<String, Vec<PathBuf>>,
    swaps: HashSet<String>,
    holders: HashMap<String, Vec<String>>,
    /// The devices of each btrfs filesystem, which only names one of them in the mount table.
    pools: Vec<Vec<String>>,
    /// Each disk's partitions as the kernel has them, UDisks' list aside.
    parts: HashMap<String, Vec<String>>,
    /// The files loop devices are reading, such as a live system's image on the stick it booted from.
    loop_files: Vec<PathBuf>,
}

fn unescape(s: &str) -> String {
    s.replace("\\040", " ").replace("\\011", "\t").replace("\\012", "\n").replace("\\134", "\\")
}

fn name_of(device: &Path) -> String {
    let real = std::fs::canonicalize(device).unwrap_or_else(|_| device.to_path_buf());
    real.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn entries(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default()
}

impl InUse {
    pub fn read() -> InUse {
        let mut u = InUse::default();
        u.add_mounts(&std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default(), |number| std::fs::canonicalize(format!("/sys/dev/block/{number}")).ok().map(|p| name_of(&p)));
        for line in std::fs::read_to_string("/proc/swaps").unwrap_or_default().lines().skip(1) {
            if let Some(source) = line.split_whitespace().next() {
                u.swaps.insert(name_of(Path::new(&unescape(source))));
            }
        }
        for name in entries(Path::new("/sys/class/block")) {
            let held = entries(&Path::new("/sys/class/block").join(&name).join("holders"));
            if !held.is_empty() {
                u.holders.insert(name, held);
            }
        }
        for name in entries(Path::new("/sys/block")) {
            let dir = Path::new("/sys/block").join(&name);
            let parts: Vec<String> = entries(&dir).into_iter().filter(|p| dir.join(p).join("partition").exists()).collect();
            if !parts.is_empty() {
                u.parts.insert(name.clone(), parts);
            }
            let Ok(backing) = std::fs::read_to_string(dir.join("loop/backing_file")) else { continue };
            u.add_loop(&name, backing.trim_end_matches('\n'));
        }
        for pool in entries(Path::new("/sys/fs/btrfs")) {
            let devices = entries(&Path::new("/sys/fs/btrfs").join(pool).join("devices"));
            if devices.len() > 1 {
                u.pools.push(devices);
            }
        }
        u
    }

    /// Reads /proc/self/mountinfo. `by_number` names the device with a "major:minor" number.
    fn add_mounts(&mut self, mountinfo: &str, by_number: impl Fn(&str) -> Option<String>) {
        for line in mountinfo.lines() {
            let Some((left, right)) = line.split_once(" - ") else { continue };
            let mut l = left.split(' ');
            let (Some(number), Some(at)) = (l.nth(2), l.nth(1)) else { continue };
            let source = right.split(' ').nth(1).unwrap_or_default();
            let name = by_number(number).or_else(|| source.starts_with("/dev/").then(|| name_of(Path::new(&unescape(source)))));
            if let Some(name) = name {
                self.mounts.entry(name).or_default().push(PathBuf::from(unescape(at)));
            }
        }
    }

    /// A loop device reading `backing`: a device it's built on, or a file to look for on the disks.
    fn add_loop(&mut self, name: &str, backing: &str) {
        let backing = backing.trim_end_matches(" (deleted)");
        if backing.starts_with("/dev/") {
            self.holders.entry(name_of(Path::new(backing))).or_default().push(name.to_string());
        } else if !backing.is_empty() {
            self.loop_files.push(PathBuf::from(backing));
        }
    }

    /// `name` and everything built on it, and the other devices of its btrfs filesystem.
    fn with_holders(&self, name: &str) -> Vec<String> {
        let mut all = vec![name.to_string()];
        for pool in self.pools.iter().filter(|p| p.iter().any(|d| d == name)) {
            all.extend(pool.iter().filter(|d| *d != name).cloned());
        }
        let mut i = 0;
        while i < all.len() {
            for h in self.holders.get(&all[i]).into_iter().flatten() {
                if !all.contains(h) {
                    all.push(h.clone());
                }
            }
            i += 1;
        }
        all
    }

    /// Fills in each volume's mounts, swap and holders, and whether the disk is the system's.
    pub fn apply(&self, disk: &mut Disk, home: Option<&Path>) {
        let whole = name_of(&disk.device);
        let mut system = false;
        let mut look = |name: &str| {
            let mut mounts = Vec::new();
            let mut swap = false;
            for n in self.with_holders(name) {
                mounts.extend(self.mounts.get(&n).into_iter().flatten().cloned());
                swap |= self.swaps.contains(&n);
            }
            system |= swap || mounts.iter().any(|m| system_mount(m, home));
            (mounts, swap, self.holders.contains_key(name))
        };
        let (mut all, _, whole_held) = look(&whole);
        // Partitions UDisks didn't list count too.
        for part in self.parts.get(&whole).into_iter().flatten() {
            all.extend(look(part).0);
        }
        for v in &mut disk.volumes {
            (v.mounts, v.swap, v.held) = look(&name_of(&v.device));
            v.held |= whole_held;
            v.used = v.mounts.first().and_then(|m| used(m));
            all.extend(v.mounts.iter().cloned());
        }
        // A loop device reading a file on this disk: a live system's image, or a disk image in use.
        system |= self.loop_files.iter().any(|f| all.iter().any(|m| f.starts_with(m)));
        disk.system = system;
    }
}

/// The bytes used on the filesystem mounted at `at`.
fn used(at: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(at.as_os_str().as_bytes()).ok()?;
    // SAFETY: a NUL-terminated path, and a zeroed struct for the kernel to fill.
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(path.as_ptr(), &mut s) } != 0 {
        return None;
    }
    Some((s.f_blocks as u64).saturating_sub(s.f_bfree as u64) * s.f_frsize as u64)
}

type Props = HashMap<String, OwnedValue>;
pub type Objects = HashMap<OwnedObjectPath, HashMap<zbus::names::OwnedInterfaceName, Props>>;

fn get<T: TryFrom<OwnedValue>>(p: Option<&Props>, key: &str) -> Option<T> {
    p?.get(key)?.try_clone().ok()?.try_into().ok()
}

fn text(p: Option<&Props>, key: &str) -> String {
    get::<String>(p, key).unwrap_or_default()
}

fn flag(p: Option<&Props>, key: &str) -> bool {
    get::<bool>(p, key).unwrap_or_default()
}

/// A NUL-terminated byte string, as UDisks gives paths.
fn path_of(p: Option<&Props>, key: &str) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    let mut bytes = get::<Vec<u8>>(p, key).unwrap_or_default();
    bytes.retain(|b| *b != 0);
    PathBuf::from(std::ffi::OsString::from_vec(bytes))
}

fn object_of(p: Option<&Props>, key: &str) -> String {
    let path = get::<OwnedObjectPath>(p, key).map(|o| o.as_str().to_string()).unwrap_or_default();
    if path == "/" { String::new() } else { path }
}

/// The disks in UDisks' objects, before the kernel's say on what's in use.
pub fn from_udisks(objects: &Objects) -> Vec<Disk> {
    let by_path: HashMap<&str, HashMap<&str, &Props>> = objects.iter().map(|(o, i)| (o.as_str(), i.iter().map(|(n, p)| (n.as_str(), p)).collect())).collect();
    let iface = |object: &str, name: &str| by_path.get(object).and_then(|i| i.get(format!("{SERVICE}.{name}").as_str()).copied());
    let volume = |object: &str, number: u32| {
        let block = iface(object, "Block");
        Volume { object: object.to_string(), device: path_of(block, "Device"), number, size: get(block, "Size").unwrap_or_default(), fs: text(block, "IdType"), label: text(block, "IdLabel"), ..Volume::default() }
    };
    let mut disks = Vec::new();
    for &object in by_path.keys() {
        let block = iface(object, "Block");
        if block.is_none() || iface(object, "Partition").is_some() {
            continue;
        }
        let drive_object = object_of(block, "Drive");
        let looped = iface(object, "Loop");
        // Unlocked volumes, LVM, RAID and zram have no drive of their own.
        if drive_object.is_empty() && looped.is_none() {
            continue;
        }
        let size: u64 = get(block, "Size").unwrap_or_default();
        if looped.is_some() && size == 0 {
            continue;
        }
        let drive = iface(&drive_object, "Drive");
        let table = iface(object, "PartitionTable");
        let mut volumes: Vec<Volume> = by_path
            .keys()
            .filter_map(|&o| {
                let part = iface(o, "Partition")?;
                (object_of(Some(part), "Table") == object && !flag(Some(part), "IsContainer")).then(|| volume(o, get(Some(part), "Number").unwrap_or_default()))
            })
            .collect();
        volumes.sort_by_key(|v| v.number);
        if table.is_none() && !text(block, "IdType").is_empty() {
            volumes.push(volume(object, 0));
        }
        let mut name = [text(drive, "Vendor"), text(drive, "Model")].join(" ").trim().to_string();
        if let Some(file) = looped.map(|l| path_of(Some(l), "BackingFile")) {
            name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        }
        let optical = get::<Vec<String>>(drive, "MediaCompatibility").unwrap_or_default().iter().any(|m| m.starts_with("optical"));
        let bus = if looped.is_some() { "loop".to_string() } else { text(drive, "ConnectionBus") };
        // SATA and NVMe drives don't say their bus; the controller's name does.
        let device = path_of(block, "Device");
        let bus = if bus.is_empty() && name_of(&device).starts_with("nvme") { "nvme".to_string() } else { bus };
        disks.push(Disk {
            object: object.to_string(),
            device,
            name,
            serial: text(drive, "Serial"),
            size,
            bus,
            removable: flag(drive, "Removable") || flag(drive, "MediaRemovable"),
            optical,
            read_only: flag(block, "ReadOnly"),
            ejectable: flag(drive, "Ejectable"),
            can_power_off: flag(drive, "CanPowerOff"),
            health: health(iface(&drive_object, "Drive.Ata"), iface(&drive_object, "NVMe.Controller")),
            table: table.map(|t| text(Some(t), "Type")).unwrap_or_default(),
            volumes,
            drive: drive_object,
            system: false,
        });
    }
    disks.sort_by(|a, b| (a.portable(), &a.device).cmp(&(b.portable(), &b.device)));
    disks
}

fn celsius(kelvin: f64) -> Option<i32> {
    (kelvin > 0.0).then(|| (kelvin - 273.15).round() as i32)
}

fn health(ata: Option<&Props>, nvme: Option<&Props>) -> Option<Health> {
    if ata.is_some() && flag(ata, "SmartEnabled") && get::<u64>(ata, "SmartUpdated").unwrap_or_default() > 0 {
        return Some(Health { failing: flag(ata, "SmartFailing"), celsius: celsius(get::<f64>(ata, "SmartTemperature").unwrap_or_default()), hours: get::<u64>(ata, "SmartPowerOnSeconds").filter(|s| *s > 0).map(|s| s / 3600), bad_sectors: get::<i64>(ata, "SmartNumBadSectors").filter(|n| *n >= 0) });
    }
    if nvme.is_some() && get::<u64>(nvme, "SmartUpdated").unwrap_or_default() > 0 {
        return Some(Health { failing: get::<Vec<String>>(nvme, "SmartCriticalWarning").is_some_and(|w| !w.is_empty()), celsius: celsius(f64::from(get::<u16>(nvme, "SmartTemperature").unwrap_or_default())), hours: get::<u64>(nvme, "SmartPowerOnHours"), bad_sectors: None });
    }
    None
}

/// The disks in `lsblk -J -b -O`'s answer. They have no UDisks object, so nothing is done to them.
pub fn from_lsblk(json: &str) -> Vec<Disk> {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let s = |d: &serde_json::Value, k: &str| d[k].as_str().unwrap_or_default().trim().to_string();
    let n = |d: &serde_json::Value, k: &str| d[k].as_u64().or_else(|| d[k].as_str().and_then(|s| s.parse().ok()));
    let b = |d: &serde_json::Value, k: &str| d[k].as_bool().unwrap_or_else(|| d[k].as_str() == Some("1"));
    let volume = |d: &serde_json::Value, number: u32| Volume { device: PathBuf::from(s(d, "path")), number, size: n(d, "size").unwrap_or_default(), fs: s(d, "fstype"), label: s(d, "label"), ..Volume::default() };
    let mut disks = Vec::new();
    for d in v["blockdevices"].as_array().into_iter().flatten() {
        let kind = s(d, "type");
        if !(kind == "disk" || kind == "rom") || s(d, "name").starts_with("zram") {
            continue;
        }
        let mut volumes: Vec<Volume> = d["children"].as_array().into_iter().flatten().filter(|c| s(c, "type") == "part").enumerate().map(|(i, c)| volume(c, i as u32 + 1)).collect();
        if volumes.is_empty() && !s(d, "fstype").is_empty() {
            volumes.push(volume(d, 0));
        }
        disks.push(Disk {
            device: PathBuf::from(s(d, "path")),
            name: [s(d, "vendor"), s(d, "model")].join(" ").trim().to_string(),
            serial: s(d, "serial"),
            size: n(d, "size").unwrap_or_default(),
            bus: s(d, "tran"),
            removable: b(d, "rm") || b(d, "hotplug"),
            optical: kind == "rom",
            read_only: b(d, "ro"),
            table: s(d, "pttype"),
            volumes,
            ..Disk::default()
        });
    }
    disks
}

/// The system bus, connected once.
pub fn bus() -> zbus::Result<zbus::blocking::Connection> {
    static BUS: std::sync::OnceLock<zbus::blocking::Connection> = std::sync::OnceLock::new();
    if let Some(bus) = BUS.get() {
        return Ok(bus.clone());
    }
    let new = zbus::blocking::Connection::system()?;
    Ok(BUS.get_or_init(|| new).clone())
}

/// Every object UDisks knows.
pub fn objects(bus: &zbus::blocking::Connection) -> zbus::Result<Objects> {
    let manager = zbus::blocking::fdo::ObjectManagerProxy::builder(bus).destination(SERVICE)?.path("/org/freedesktop/UDisks2")?.build()?;
    Ok(manager.get_managed_objects()?)
}

/// The drives, and whether UDisks listed them (only then can anything be done to them).
pub fn list() -> (Vec<Disk>, bool) {
    let udisks = bus().and_then(|bus| objects(&bus));
    let (mut disks, full) = match udisks {
        Ok(objects) => (from_udisks(&objects), true),
        Err(_) => {
            let out = std::process::Command::new("lsblk").args(["-J", "-b", "-o", "NAME,PATH,TYPE,SIZE,VENDOR,MODEL,SERIAL,TRAN,RM,HOTPLUG,RO,PTTYPE,FSTYPE,LABEL"]).output();
            (from_lsblk(&out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()), false)
        }
    };
    let used = InUse::read();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    for d in &mut disks {
        used.apply(d, home.as_deref());
        // Soldered flash answers like a memory card, and isn't one.
        if std::fs::read_to_string(format!("/sys/class/block/{}/device/type", name_of(&d.device))).is_ok_and(|t| t.trim() == "MMC") {
            (d.bus, d.removable) = ("emmc".into(), false);
        }
    }
    (disks, full)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stick() -> Disk {
        Disk { device: "/dev/sdz".into(), bus: "usb".into(), size: 32, volumes: vec![Volume { device: "/dev/sdz1".into(), number: 1, ..Volume::default() }], ..Disk::default() }
    }

    fn after(mountinfo: &str, mut d: Disk) -> Disk {
        let mut u = InUse::default();
        u.add_mounts(mountinfo, |_| None);
        u.apply(&mut d, Some(Path::new("/data/people/sam")));
        d
    }

    #[test]
    fn a_stick_mounted_for_the_person_may_be_written() {
        let d = after("40 25 8:1 / /run/media/sam/PHOTOS rw - vfat /dev/sdz1 rw\n", stick());
        assert_eq!(d.volumes[0].mounts, vec![PathBuf::from("/run/media/sam/PHOTOS")]);
        assert_eq!(d.refusal(false), None);
    }

    #[test]
    fn root_home_and_swap_are_never_targets() {
        for at in ["/", "/home", "/boot/efi", "/data", "/var/log"] {
            let d = after(&format!("40 25 8:1 / {at} rw - ext4 /dev/sdz1 rw\n"), stick());
            assert_eq!(d.refusal(true), Some(Refusal::System), "{at}");
        }
        let mut u = InUse::default();
        u.swaps.insert("sdz1".into());
        let mut d = stick();
        u.apply(&mut d, None);
        assert_eq!(d.refusal(true), Some(Refusal::System));
    }

    #[test]
    fn a_root_on_an_unlocked_volume_or_a_pool_counts() {
        let mut u = InUse::default();
        u.add_mounts("1 0 253:0 / / rw - ext4 /dev/dm-9 rw\n", |_| None);
        u.holders.insert("sdz1".into(), vec!["dm-9".into()]);
        let mut d = stick();
        u.apply(&mut d, None);
        assert!(d.system);
        let mut u = InUse::default();
        u.add_mounts("1 0 0:30 / / rw - btrfs /dev/sdy1 rw\n", |_| None);
        u.pools.push(vec!["sdy1".into(), "sdz1".into()]);
        let mut d = stick();
        u.apply(&mut d, None);
        assert!(d.system);
    }

    #[test]
    fn a_partition_udisks_missed_still_counts() {
        let mut u = InUse::default();
        u.add_mounts("1 0 8:9 / / rw - ext4 /dev/sdz9 rw\n", |_| None);
        u.parts.insert("sdz".into(), vec!["sdz1".into(), "sdz9".into()]);
        let mut d = stick();
        u.apply(&mut d, None);
        assert_eq!(d.refusal(true), Some(Refusal::System));
    }

    #[test]
    fn the_stick_a_live_system_booted_from_is_the_system() {
        let mut u = InUse::default();
        u.add_mounts("40 25 8:1 / /run/archiso/bootmnt ro - iso9660 /dev/sdz1 ro\n", |_| None);
        u.add_loop("loop0", "/run/archiso/bootmnt/arch/x86_64/airootfs.sfs");
        let mut d = stick();
        u.apply(&mut d, None);
        assert_eq!(d.refusal(true), Some(Refusal::System));
        // A loop device over the partition itself holds it.
        let mut u = InUse::default();
        u.add_loop("loop3", "/dev/sdz1");
        let mut d = stick();
        u.apply(&mut d, None);
        assert_eq!(d.refusal(true), Some(Refusal::InUse));
        // A loop device over a file somewhere else is nothing to do with the stick.
        let mut u = InUse::default();
        u.add_mounts("40 25 8:1 / /run/media/sam/STICK rw - vfat /dev/sdz1 rw\n", |_| None);
        u.add_loop("loop0", "/var/tmp/drive.bin");
        let mut d = stick();
        u.apply(&mut d, None);
        assert_eq!(d.refusal(false), None);
    }

    #[test]
    fn internal_optical_and_loop_disks_are_refused() {
        let internal = Disk { bus: "sata".into(), ..stick() };
        assert_eq!(internal.refusal(true), Some(Refusal::Internal));
        assert_eq!(Disk { optical: true, ..stick() }.refusal(false), Some(Refusal::Optical));
        let looped = Disk { bus: "loop".into(), ..stick() };
        assert_eq!(looped.refusal(false), Some(Refusal::Internal));
        assert_eq!(looped.refusal(true), None);
        assert_eq!(Disk { read_only: true, ..stick() }.refusal(false), Some(Refusal::ReadOnly));
    }

    #[test]
    fn reads_lsblk() {
        let d = from_lsblk(
            r#"{"blockdevices":[{"name":"sdz","path":"/dev/sdz","type":"disk","size":32000,"model":"Ultra","vendor":"SanDisk ","tran":"usb","rm":true,"children":[{"name":"sdz1","path":"/dev/sdz1","type":"part","size":31000,"fstype":"vfat","label":"PHOTOS"}]},{"name":"zram0","type":"disk"}]}"#,
        );
        assert_eq!(d.len(), 1);
        assert_eq!((d[0].name.as_str(), d[0].volumes[0].label.as_str(), d[0].portable()), ("SanDisk Ultra", "PHOTOS", true));
    }
}
