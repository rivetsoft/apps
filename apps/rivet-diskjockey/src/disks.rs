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
    /// In use in a way no volume above shows: mounted or built on through the whole device, or
    /// through a partition UDisks didn't list.
    pub busy: bool,
    /// UDisks says file managers leave it out.
    pub hint_ignore: bool,
    /// UDisks says it's the computer's own.
    pub hint_system: bool,
    /// The file a loop device reads.
    pub backing: PathBuf,
    /// Who attached a loop device, by user id.
    pub set_up_by: Option<u32>,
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

    /// Plugs in from outside: USB, a memory card, or removable media. A drive on the computer's
    /// own NVMe or SATA ports never does, whatever it says: hot-swap bays report removable.
    pub fn portable(&self) -> bool {
        matches!(self.bus.as_str(), "usb" | "sdio") || (self.removable && !matches!(self.bus.as_str(), "nvme" | "sata" | "ata" | "emmc"))
    }

    /// Whether Drives leaves it out: a snap's image, a loop device or disk UDisks says to hide,
    /// or an internal disk that's all swap. Loop devices `user` attached show, as do the
    /// system's when `loops` offers them.
    pub fn hidden(&self, user: u32, loops: bool) -> bool {
        if self.is_loop() {
            let snap = self.backing.starts_with("/var/lib/snapd") || self.volumes.iter().flat_map(|v| &v.mounts).any(|m| m.starts_with("/snap") || m.starts_with("/var/lib/snapd/snap"));
            snap || (!loops && self.set_up_by != Some(user) && (self.hint_ignore || self.hint_system))
        } else {
            let all_swap = self.table.is_empty() && !self.volumes.is_empty() && self.volumes.iter().all(|v| v.fs == "swap");
            self.hint_ignore || (all_swap && !self.portable())
        }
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
        } else if self.busy || self.volumes.iter().any(|v| v.held) {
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
    /// The files the kernel is reading: what loop devices are over (a live system's image on the
    /// stick it booted from), swap files, and the folders an overlay is made of.
    files: Vec<PathBuf>,
    /// The whole disks the kernel has.
    disks: HashSet<String>,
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
        u.add_swaps(&std::fs::read_to_string("/proc/swaps").unwrap_or_default());
        for name in entries(Path::new("/sys/class/block")) {
            let held = entries(&Path::new("/sys/class/block").join(&name).join("holders"));
            if !held.is_empty() {
                u.holders.insert(name, held);
            }
        }
        for name in entries(Path::new("/sys/block")) {
            let dir = Path::new("/sys/block").join(&name);
            u.disks.insert(name.clone());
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
            let mut r = right.split(' ');
            let (kind, source, options) = (r.next().unwrap_or_default(), r.next().unwrap_or_default(), r.next().unwrap_or_default());
            // A filesystem on several devices (bcachefs) names them all, with colons between.
            let names = by_number(number).map(|n| vec![n]).unwrap_or_else(|| source.split(':').filter(|s| s.starts_with("/dev/")).map(|s| name_of(Path::new(&unescape(s)))).collect());
            for name in names {
                self.mounts.entry(name).or_default().push(PathBuf::from(unescape(at)));
            }
            // A live system's root is an overlay; the folders under it are on its disks.
            if kind == "overlay" {
                let layers = options.split(',').filter_map(|o| o.split_once('=')).filter(|(k, _)| matches!(*k, "lowerdir" | "upperdir" | "workdir"));
                self.files.extend(layers.flat_map(|(_, dirs)| dirs.split(':')).filter(|d| d.starts_with('/')).map(|d| PathBuf::from(unescape(d))));
            }
        }
    }

    /// Reads /proc/swaps: swap on a device, or in a file on one.
    fn add_swaps(&mut self, swaps: &str) {
        for source in swaps.lines().skip(1).filter_map(|l| l.split_whitespace().next()) {
            let source = unescape(source);
            let source = source.trim_end_matches("(deleted)");
            if source.starts_with("/dev/") {
                self.swaps.insert(name_of(Path::new(source)));
            } else {
                self.files.push(PathBuf::from(source));
            }
        }
    }

    /// Whether the kernel has `device` as a whole disk. A partition, or a device that's gone,
    /// isn't one, whatever UDisks said.
    pub fn is_disk(&self, device: &Path) -> bool {
        self.disks.contains(&name_of(device))
    }

    /// A loop device reading `backing`: a device it's built on, or a file to look for on the disks.
    fn add_loop(&mut self, name: &str, backing: &str) {
        let backing = backing.trim_end_matches(" (deleted)");
        if backing.starts_with("/dev/") {
            self.holders.entry(name_of(Path::new(backing))).or_default().push(name.to_string());
        } else if !backing.is_empty() {
            self.files.push(PathBuf::from(backing));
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

    /// Fills in each volume's mounts, swap and holders, and whether the disk is the system's or
    /// in use. What UDisks already said about a volume is added to, never taken away.
    pub fn apply(&self, disk: &mut Disk, home: Option<&Path>) {
        let whole = name_of(&disk.device);
        let look = |name: &str| {
            let mut mounts = Vec::new();
            let mut swap = false;
            for n in self.with_holders(name) {
                mounts.extend(self.mounts.get(&n).into_iter().flatten().cloned());
                swap |= self.swaps.contains(&n);
            }
            (mounts, swap, self.holders.contains_key(name))
        };
        let listed: Vec<String> = disk.volumes.iter().map(|v| name_of(&v.device)).collect();
        let (mut all, mut swap, whole_held) = look(&whole);
        // Used through the whole device with no volume to show it: a loop device over the disk.
        let mut busy = !listed.contains(&whole) && (whole_held || !all.is_empty());
        // Partitions UDisks didn't list count too.
        for part in self.parts.get(&whole).into_iter().flatten().filter(|p| !listed.contains(p)) {
            let (mounts, swapping, held) = look(part);
            busy |= held || !mounts.is_empty();
            swap |= swapping;
            all.extend(mounts);
        }
        for (v, name) in disk.volumes.iter_mut().zip(&listed) {
            let (mounts, swapping, held) = look(name);
            for at in mounts {
                if !v.mounts.contains(&at) {
                    v.mounts.push(at);
                }
            }
            v.swap |= swapping;
            v.held |= held || whole_held;
            v.used = v.mounts.first().and_then(|m| used(m));
            swap |= v.swap;
            all.extend(v.mounts.iter().cloned());
        }
        disk.busy |= busy;
        // A file the kernel is reading on this disk: a live system's image, a disk image in use,
        // a swap file.
        disk.system |= swap || all.iter().any(|m| system_mount(m, home)) || self.files.iter().any(|f| all.iter().any(|m| f.starts_with(m)));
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

fn bytes_path(mut bytes: Vec<u8>) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    bytes.retain(|b| *b != 0);
    PathBuf::from(std::ffi::OsString::from_vec(bytes))
}

/// A NUL-terminated byte string, as UDisks gives paths.
fn path_of(p: Option<&Props>, key: &str) -> PathBuf {
    bytes_path(get::<Vec<u8>>(p, key).unwrap_or_default())
}

fn bytes_text(p: Option<&Props>, key: &str) -> String {
    path_of(p, key).to_string_lossy().into_owned()
}

/// What a disk is wired to when it's inside the computer, from its path in /sys: "nvme" or
/// "sata". Nothing for a disk that hangs off USB, whatever bridge is in its case.
pub fn wired(sys: &Path) -> Option<&'static str> {
    let parts: Vec<_> = sys.iter().map(|p| p.to_string_lossy()).collect();
    let numbered = |p: &str, word: &str| p.strip_prefix(word).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    if parts.iter().any(|p| numbered(p, "usb")) {
        None
    } else if parts.iter().any(|p| p == "nvme" || p.starts_with("nvme-")) {
        Some("nvme")
    } else if parts.iter().any(|p| numbered(p, "ata")) {
        Some("sata")
    } else {
        None
    }
}

fn object_of(p: Option<&Props>, key: &str) -> String {
    let path = get::<OwnedObjectPath>(p, key).map(|o| o.as_str().to_string()).unwrap_or_default();
    if path == "/" { String::new() } else { path }
}

/// The disks in UDisks' objects, before the kernel's say on what's in use.
pub fn from_udisks(objects: &Objects) -> Vec<Disk> {
    let by_path: HashMap<&str, HashMap<&str, &Props>> = objects.iter().map(|(o, i)| (o.as_str(), i.iter().map(|(n, p)| (n.as_str(), p)).collect())).collect();
    let iface = |object: &str, name: &str| by_path.get(object).and_then(|i| i.get(format!("{SERVICE}.{name}").as_str()).copied());
    // What UDisks sees mounted, which is the system's own view when this runs in a container.
    let mounted = |object: &str| -> Vec<PathBuf> { get::<Vec<Vec<u8>>>(iface(object, "Filesystem"), "MountPoints").unwrap_or_default().into_iter().map(bytes_path).filter(|p| p.is_absolute()).collect() };
    // The volumes unlocked from an encrypted one.
    let opened = |object: &str| -> Vec<&str> { by_path.keys().copied().filter(|&o| object_of(iface(o, "Block"), "CryptoBackingDevice") == object).collect() };
    let volume = |object: &str, number: u32| {
        let block = iface(object, "Block");
        let inside = opened(object);
        let mounts = std::iter::once(object).chain(inside.iter().copied()).flat_map(&mounted).collect();
        let swap = std::iter::once(object).chain(inside.iter().copied()).any(|o| flag(iface(o, "Swapspace"), "Active"));
        Volume { object: object.to_string(), device: path_of(block, "Device"), number, size: get(block, "Size").unwrap_or_default(), fs: text(block, "IdType"), label: text(block, "IdLabel"), mounts, swap, held: !inside.is_empty(), ..Volume::default() }
    };
    // Whether /etc/fstab puts it somewhere the system needs, mounted now or not (an EFI partition
    // mounted on demand), or uses it as swap.
    let planned = |object: &str| {
        let entries = get::<Vec<(String, HashMap<String, OwnedValue>)>>(iface(object, "Block"), "Configuration").unwrap_or_default();
        entries.iter().filter(|(kind, _)| kind == "fstab").any(|(_, e)| bytes_text(Some(e), "type") == "swap" || system_mount(&path_of(Some(e), "dir"), None))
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
        // Nothing can be checked about a device with no path.
        if !path_of(block, "Device").starts_with("/dev") {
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
        let backing = looped.map(|l| path_of(Some(l), "BackingFile"));
        if let Some(file) = &backing {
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
            system: planned(object) || volumes.iter().any(|v| planned(&v.object)),
            volumes,
            drive: drive_object,
            busy: false,
            hint_ignore: flag(block, "HintIgnore"),
            hint_system: flag(block, "HintSystem"),
            backing: backing.unwrap_or_default(),
            set_up_by: get(looped, "SetupByUID"),
        });
    }
    disks.sort_by(|a, b| (a.is_loop(), a.portable(), &a.device).cmp(&(b.is_loop(), b.portable(), &b.device)));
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

/// The drives Drives shows, and whether UDisks listed them (only then can anything be done to them).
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
    // A partition UDisks hasn't finished describing, or a device that went away, is no disk.
    disks.retain(|d| !full || used.is_disk(&d.device));
    let home = std::env::var_os("HOME").map(PathBuf::from);
    for d in &mut disks {
        used.apply(d, home.as_deref());
        if let Some(bus) = std::fs::canonicalize(format!("/sys/class/block/{}", name_of(&d.device))).ok().and_then(|sys| wired(&sys)) {
            d.bus = bus.into();
        }
        // Soldered flash answers like a memory card, and isn't one.
        if std::fs::read_to_string(format!("/sys/class/block/{}/device/type", name_of(&d.device))).is_ok_and(|t| t.trim() == "MMC") {
            (d.bus, d.removable) = ("emmc".into(), false);
        }
    }
    // SAFETY: getuid only reads this process's user id.
    let user = unsafe { libc::getuid() };
    disks.retain(|d| !d.hidden(user, loops()));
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
    fn a_drive_on_the_computers_own_ports_is_never_a_target() {
        // A hot-swap bay, or a controller that says so, reports removable.
        for bus in ["nvme", "sata", "emmc"] {
            let d = Disk { bus: bus.into(), removable: true, ..stick() };
            assert_eq!(d.refusal(true), Some(Refusal::Internal), "{bus}");
        }
        assert_eq!(Disk { bus: String::new(), removable: true, ..stick() }.refusal(false), None);
        assert_eq!(wired(Path::new("/sys/devices/pci0000:00/0000:00:01.2/0000:02:00.0/nvme/nvme0/nvme0n1")), Some("nvme"));
        assert_eq!(wired(Path::new("/sys/devices/virtual/nvme-subsystem/nvme-subsys0/nvme0n1")), Some("nvme"));
        assert_eq!(wired(Path::new("/sys/devices/pci0000:00/0000:00:17.0/ata3/host2/target2:0:0/2:0:0:0/block/sda")), Some("sata"));
        // A SATA or NVMe drive in a USB case.
        assert_eq!(wired(Path::new("/sys/devices/pci0000:00/0000:00:14.0/usb2/2-1/2-1:1.0/host6/target6:0:0/6:0:0:0/block/sdb")), None);
        assert_eq!(wired(Path::new("/sys/devices/pci0000:00/0000:00:1c.0/0000:03:00.0/rtsx_pci_sdmmc.0/mmc_host/mmc0/mmc0:aaaa/block/mmcblk0")), None);
        assert_eq!(wired(Path::new("/sys/devices/virtual/block/loop0")), None);
    }

    #[test]
    fn a_disk_used_with_no_volume_to_show_it_is_in_use() {
        let bare = Disk { volumes: Vec::new(), ..stick() };
        // A loop device over the whole disk, mounted where the person keeps things.
        let mut u = InUse::default();
        u.add_loop("loop5", "/dev/sdz");
        u.add_mounts("40 25 7:5 / /mnt/work rw - ext4 /dev/loop5 rw\n", |_| None);
        let mut d = bare.clone();
        u.apply(&mut d, None);
        assert_eq!(d.refusal(false), Some(Refusal::InUse));
        // Held with nothing mounted at all.
        let mut u = InUse::default();
        u.holders.insert("sdz".into(), vec!["dm-4".into()]);
        let mut d = bare.clone();
        u.apply(&mut d, None);
        assert_eq!(d.refusal(false), Some(Refusal::InUse));
        // A partition UDisks didn't list, mounted or built on.
        let mut u = InUse::default();
        u.parts.insert("sdz".into(), vec!["sdz1".into(), "sdz9".into()]);
        u.add_mounts("40 25 8:9 / /mnt/data rw - ext4 /dev/sdz9 rw\n", |_| None);
        let mut d = stick();
        u.apply(&mut d, None);
        assert_eq!(d.refusal(false), Some(Refusal::InUse));
        let mut u = InUse::default();
        u.parts.insert("sdz".into(), vec!["sdz1".into(), "sdz9".into()]);
        u.holders.insert("sdz9".into(), vec!["md0".into()]);
        let mut d = stick();
        u.apply(&mut d, None);
        assert_eq!(d.refusal(false), Some(Refusal::InUse));
        // The listed partitions alone leave it free.
        let mut u = InUse::default();
        u.parts.insert("sdz".into(), vec!["sdz1".into()]);
        let mut d = stick();
        u.apply(&mut d, None);
        assert_eq!(d.refusal(false), None);
    }

    #[test]
    fn swap_files_overlays_and_filesystems_on_several_devices_count() {
        let mounted = "40 25 8:1 / /run/media/sam/STICK rw - ext4 /dev/sdz1 rw\n";
        let mut u = InUse::default();
        u.add_mounts(mounted, |_| None);
        u.add_swaps("Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority\n/run/media/sam/STICK/swap\\040file file\t\t1048572\t\t0\t\t-2\n/dev/zram0 partition\t\t65050620\t\t0\t\t100\n");
        assert_eq!(u.files, vec![PathBuf::from("/run/media/sam/STICK/swap file")]);
        let mut d = stick();
        u.apply(&mut d, None);
        assert_eq!(d.refusal(false), Some(Refusal::System));
        // A live system copied to memory that keeps its changes on the stick.
        let mut u = InUse::default();
        u.add_mounts("40 25 8:1 / /run/archiso/cowspace rw - ext4 /dev/sdz1 rw\n1 0 0:40 / / rw - overlay airootfs rw,lowerdir=/run/archiso/airootfs,upperdir=/run/archiso/cowspace/persistent_RIVET/x86_64/upperdir,workdir=/run/archiso/cowspace/persistent_RIVET/x86_64/workdir\n", |_| None);
        let mut d = stick();
        u.apply(&mut d, None);
        assert_eq!(d.refusal(false), Some(Refusal::System));
        // bcachefs names every device of a root that spans them.
        let mut u = InUse::default();
        u.add_mounts("1 0 0:41 / / rw - bcachefs /dev/sdy1:/dev/sdz1 rw\n", |_| None);
        let mut d = stick();
        u.apply(&mut d, None);
        assert_eq!(d.refusal(false), Some(Refusal::System));
    }

    fn val<'a>(v: impl Into<zbus::zvariant::Value<'a>>) -> OwnedValue {
        v.into().try_to_owned().unwrap()
    }

    fn bytes(text: &str) -> OwnedValue {
        val([text.as_bytes(), &[0]].concat())
    }

    fn object(path: &str) -> OwnedValue {
        val(zbus::zvariant::ObjectPath::try_from(path.to_string()).unwrap())
    }

    /// What UDisks says of one interface of one object: `(object, interface, properties)`.
    type Said = (&'static str, &'static str, Vec<(&'static str, OwnedValue)>);

    /// UDisks' objects.
    fn udisks(all: Vec<Said>) -> Objects {
        let mut objects = Objects::new();
        for (path, interface, props) in all {
            let name = zbus::names::OwnedInterfaceName::try_from(format!("{SERVICE}.{interface}")).unwrap();
            objects.entry(OwnedObjectPath::try_from(path).unwrap()).or_default().insert(name, props.into_iter().map(|(k, v)| (k.to_string(), v)).collect());
        }
        objects
    }

    fn usb_stick() -> Vec<Said> {
        vec![
            ("/d/stick", "Drive", vec![("ConnectionBus", val("usb")), ("Removable", val(true)), ("Model", val("Ultra"))]),
            ("/b/sdz", "Block", vec![("Device", bytes("/dev/sdz")), ("Drive", object("/d/stick")), ("Size", val(32u64))]),
            ("/b/sdz", "PartitionTable", vec![("Type", val("gpt"))]),
            ("/b/sdz1", "Block", vec![("Device", bytes("/dev/sdz1")), ("Drive", object("/d/stick")), ("Size", val(30u64)), ("IdType", val("ext4"))]),
            ("/b/sdz1", "Partition", vec![("Table", object("/b/sdz")), ("Number", val(1u32))]),
        ]
    }

    /// The one disk in `objects`, with nothing known from this process's own /proc and /sys:
    /// what a program in a container sees of the computer's mounts.
    fn seen(objects: Vec<Said>) -> Disk {
        let mut disks = from_udisks(&udisks(objects));
        assert_eq!(disks.len(), 1);
        let mut d = disks.remove(0);
        InUse::default().apply(&mut d, None);
        d
    }

    #[test]
    fn what_udisks_sees_mounted_counts_where_this_program_cant_see_it() {
        assert_eq!(seen(usb_stick()).refusal(false), None);
        // The computer's root, seen by UDisks alone.
        let mut all = usb_stick();
        all.push(("/b/sdz1", "Filesystem", vec![("MountPoints", val(vec![[b"/".as_slice(), &[0]].concat()]))]));
        let d = seen(all);
        assert_eq!(d.volumes[0].mounts, vec![PathBuf::from("/")]);
        assert_eq!(d.refusal(false), Some(Refusal::System));
        // Swap.
        let mut all = usb_stick();
        all.push(("/b/sdz1", "Swapspace", vec![("Active", val(true))]));
        assert_eq!(seen(all).refusal(false), Some(Refusal::System));
        // An encrypted partition, unlocked and holding the home folders.
        let mut all = usb_stick();
        all.push(("/b/dm_2d0", "Block", vec![("Device", bytes("/dev/dm-0")), ("CryptoBackingDevice", object("/b/sdz1")), ("Size", val(29u64)), ("IdType", val("ext4"))]));
        all.push(("/b/dm_2d0", "Filesystem", vec![("MountPoints", val(vec![[b"/home".as_slice(), &[0]].concat()]))]));
        let d = seen(all);
        assert!(d.volumes[0].held);
        assert_eq!(d.refusal(false), Some(Refusal::System));
        // The same, mounted for the person: in use, and theirs to close first.
        let mut all = usb_stick();
        all.push(("/b/dm_2d0", "Block", vec![("Device", bytes("/dev/dm-0")), ("CryptoBackingDevice", object("/b/sdz1")), ("Size", val(29u64))]));
        assert_eq!(seen(all).refusal(false), Some(Refusal::InUse));
    }

    #[test]
    fn a_partition_fstab_gives_the_system_counts_when_its_not_mounted() {
        let fstab = |dir: &str, kind: &str| {
            let entry: HashMap<String, zbus::zvariant::Value> = [("dir".to_string(), zbus::zvariant::Value::from([dir.as_bytes(), &[0]].concat())), ("type".to_string(), zbus::zvariant::Value::from([kind.as_bytes(), &[0]].concat()))].into();
            val(vec![("fstab".to_string(), entry)])
        };
        for (dir, kind, system) in [("/efi", "vfat", true), ("none", "swap", true), ("/mnt/backup", "ext4", false)] {
            let mut all = usb_stick();
            all[3].2.push(("Configuration", fstab(dir, kind)));
            assert_eq!(seen(all).refusal(false), system.then_some(Refusal::System), "{dir}");
        }
    }

    #[test]
    fn a_reply_that_makes_no_sense_offers_nothing() {
        // No device path: nothing about it could be checked.
        let mut all = usb_stick();
        all[1].2[0] = ("Device", val(Vec::<u8>::new()));
        assert_eq!(from_udisks(&udisks(all)), Vec::new());
        let mut all = usb_stick();
        all[1].2[0] = ("Device", val("/dev/sdz"));
        assert_eq!(from_udisks(&udisks(all)), Vec::new());
        // A partition UDisks hasn't said is one looks like a disk of its own; the kernel knows.
        let mut all = usb_stick();
        all.pop();
        let disks = from_udisks(&udisks(all));
        assert_eq!(disks.len(), 2);
        let mut u = InUse::default();
        u.disks.insert("sdz".into());
        let real: Vec<_> = disks.iter().filter(|d| u.is_disk(&d.device)).map(|d| d.device.clone()).collect();
        assert_eq!(real, vec![PathBuf::from("/dev/sdz")]);
        // Properties of the wrong type read as unknown, which is never "removable".
        let mut all = usb_stick();
        all[0].2 = vec![("ConnectionBus", val(7u32)), ("Removable", val("yes"))];
        assert_eq!(seen(all).refusal(false), Some(Refusal::Internal));
    }

    fn loop_device(path: &'static str, device: &str, file: &str, user: u32, hints: (bool, bool), mount: Option<&str>) -> Vec<Said> {
        let mut all = vec![(path, "Block", vec![("Device", bytes(device)), ("Size", val(64u64)), ("IdType", val("squashfs")), ("HintIgnore", val(hints.0)), ("HintSystem", val(hints.1))]), (path, "Loop", vec![("BackingFile", bytes(file)), ("SetupByUID", val(user))])];
        if let Some(at) = mount {
            all.push((path, "Filesystem", vec![("MountPoints", val(vec![[at.as_bytes(), &[0]].concat()]))]));
        }
        all
    }

    /// The devices of `objects` that Drives shows user 1000.
    fn listed(objects: Vec<Said>, loops: bool) -> Vec<String> {
        let mut disks = from_udisks(&udisks(objects));
        for d in &mut disks {
            InUse::default().apply(d, None);
        }
        disks.iter().filter(|d| !d.hidden(1000, loops)).map(|d| d.device.display().to_string()).collect()
    }

    fn computer() -> Vec<Said> {
        let mut all = usb_stick();
        all.extend([
            ("/d/nvme", "Drive", vec![("Model", val("SSD"))]),
            ("/b/nvme0n1", "Block", vec![("Device", bytes("/dev/nvme0n1")), ("Drive", object("/d/nvme")), ("Size", val(512u64)), ("HintSystem", val(true))]),
            ("/b/nvme0n1", "PartitionTable", vec![("Type", val("gpt"))]),
            ("/b/zram0", "Block", vec![("Device", bytes("/dev/zram0")), ("Size", val(8u64)), ("IdType", val("swap")), ("HintSystem", val(true))]),
        ]);
        all.extend(loop_device("/b/loop0", "/dev/loop0", "/var/lib/snapd/snaps/core22_1.snap", 0, (true, true), Some("/snap/core22/1")));
        all.extend(loop_device("/b/loop1", "/dev/loop1", "/home/sam/debian.iso", 1000, (false, true), None));
        all
    }

    #[test]
    fn drives_shows_real_disks_and_the_persons_own_images() {
        assert_eq!(listed(computer(), false), ["/dev/nvme0n1", "/dev/sdz", "/dev/loop1"]);
    }

    #[test]
    fn snaps_and_the_systems_loop_devices_are_left_out() {
        // A snap, however it's told apart, even one the person's own user id attached.
        for (file, at) in [("/var/lib/snapd/snaps/vivaldi_1.snap", None), ("/tmp/a.snap", Some("/snap/vivaldi/1")), ("/tmp/a.snap", Some("/var/lib/snapd/snap/vivaldi/1"))] {
            assert!(listed(loop_device("/b/loop0", "/dev/loop0", file, 1000, (false, false), at), true).is_empty(), "{file} {at:?}");
        }
        // Root's or another person's, when UDisks says to hide it or that it's the system's.
        for (user, hints) in [(0, (true, false)), (0, (false, true)), (1001, (false, true))] {
            assert!(listed(loop_device("/b/loop0", "/dev/loop0", "/var/tmp/drive.bin", user, hints, None), false).is_empty(), "{user} {hints:?}");
        }
        // The same one is there for a run that offers loop devices, and one with no hint shows.
        assert_eq!(listed(loop_device("/b/loop0", "/dev/loop0", "/var/tmp/drive.bin", 0, (false, true), None), true), ["/dev/loop0"]);
        assert_eq!(listed(loop_device("/b/loop0", "/dev/loop0", "/var/tmp/drive.bin", 0, (false, false), None), false), ["/dev/loop0"]);
    }

    #[test]
    fn images_locked_sticks_and_empty_readers_stay() {
        // A hybrid ISO the person attached, with its partitions read.
        let mut iso = loop_device("/b/loop7", "/dev/loop7", "/home/sam/Downloads/debian.iso", 1000, (false, true), None);
        iso.push(("/b/loop7", "PartitionTable", vec![("Type", val("dos"))]));
        iso.push(("/b/loop7p1", "Block", vec![("Device", bytes("/dev/loop7p1")), ("Size", val(60u64)), ("IdType", val("iso9660")), ("HintSystem", val(true))]));
        iso.push(("/b/loop7p1", "Partition", vec![("Table", object("/b/loop7")), ("Number", val(1u32))]));
        assert_eq!(listed(iso, false), ["/dev/loop7"]);
        // An encrypted stick, unlocked: the stick is listed, the volume opened from it isn't.
        let mut locked = usb_stick();
        locked[3].2.push(("IdType", val("crypto_LUKS")));
        locked.push(("/b/dm_2d0", "Block", vec![("Device", bytes("/dev/dm-0")), ("CryptoBackingDevice", object("/b/sdz1")), ("Size", val(29u64)), ("IdType", val("ext4"))]));
        assert_eq!(listed(locked, false), ["/dev/sdz"]);
        // A card reader with no card in it.
        let reader = vec![("/d/reader", "Drive", vec![("ConnectionBus", val("usb")), ("MediaRemovable", val(true)), ("MediaAvailable", val(false))]), ("/b/sdy", "Block", vec![("Device", bytes("/dev/sdy")), ("Drive", object("/d/reader")), ("Size", val(0u64))])];
        assert_eq!(listed(reader, false), ["/dev/sdy"]);
    }

    #[test]
    fn ignored_and_swap_only_disks_are_left_out() {
        let mut all = usb_stick();
        all[1].2.push(("HintIgnore", val(true)));
        assert!(listed(all, false).is_empty());
        let swap = Disk { bus: "sata".into(), volumes: vec![Volume { fs: "swap".into(), ..Volume::default() }], ..Disk::default() };
        assert!(swap.hidden(1000, false));
        // A stick made into swap stays, so it can be formatted again.
        assert!(!Disk { bus: "usb".into(), ..swap.clone() }.hidden(1000, false));
        // A partitioned disk with swap on it stays.
        assert!(!Disk { table: "gpt".into(), ..swap }.hidden(1000, false));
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
