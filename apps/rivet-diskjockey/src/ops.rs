//! What is done to a drive, all of it through UDisks, which asks for a password when the system
//! wants one. Nothing here runs as root itself.

use std::collections::HashMap;
use std::fs::File;

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedFd, Value};

use crate::disks::{self, Disk, Refusal, SERVICE};

/// How something went wrong.
#[derive(Clone, Debug, PartialEq)]
pub enum Fail {
    /// The disk may not be erased.
    Refused(Refusal),
    /// The drive isn't the one that was chosen any more.
    Gone,
    /// The person closed the password window.
    Dismissed,
    NotAllowed,
    Busy,
    /// The image doesn't match the SHA256 given.
    Checksum,
    /// The drive read back differently from what was written.
    Differs,
    TooBig,
    Cancelled,
    /// The compressed image can't be unpacked.
    Corrupt,
    /// A format of image that has to be unpacked first.
    Packed,
    /// The image is on the drive it would be written to.
    ImageOnTarget,
    /// The drive stopped answering partway: unplugged, or failing.
    Io,
    /// The image file changed after it was checked.
    Changed,
    /// What the system said.
    Other(String),
}

impl From<zbus::Error> for Fail {
    fn from(e: zbus::Error) -> Fail {
        let zbus::Error::MethodError(name, message, _) = &e else { return Fail::Other(e.to_string()) };
        match name.as_str().rsplit('.').next().unwrap_or_default() {
            "NotAuthorizedDismissed" => Fail::Dismissed,
            "NotAuthorized" | "NotAuthorizedCanObtain" => Fail::NotAllowed,
            "DeviceBusy" => Fail::Busy,
            "Cancelled" => Fail::Cancelled,
            _ => Fail::Other(message.clone().unwrap_or_else(|| name.to_string())),
        }
    }
}

impl From<std::io::Error> for Fail {
    fn from(e: std::io::Error) -> Fail {
        match e.raw_os_error() {
            Some(libc::ENOSPC) => Fail::TooBig,
            Some(libc::EBUSY) => Fail::Busy,
            // The device went away: unplugged, or its reader was.
            Some(libc::ENODEV | libc::ENXIO | libc::ESHUTDOWN) => Fail::Gone,
            Some(libc::EIO) => Fail::Io,
            #[cfg(target_os = "linux")]
            Some(libc::ENOMEDIUM) => Fail::Io,
            _ => Fail::Other(e.to_string()),
        }
    }
}

type Options<'a> = HashMap<&'a str, Value<'a>>;

fn proxy<'a>(bus: &Connection, object: &'a str, interface: &str) -> Result<Proxy<'a>, Fail> {
    Ok(Proxy::new(bus, SERVICE, object, format!("{SERVICE}.{interface}"))?)
}

fn system() -> Result<Connection, Fail> {
    Ok(disks::bus()?)
}

pub fn mount(volume: &str) -> Result<String, Fail> {
    let bus = system()?;
    Ok(proxy(&bus, volume, "Filesystem")?.call("Mount", &(Options::new(),))?)
}

/// Unmounts a filesystem; one that isn't mounted (any more) is fine.
pub fn unmount(volume: &str) -> Result<(), Fail> {
    let bus = system()?;
    match proxy(&bus, volume, "Filesystem")?.call::<_, _, ()>("Unmount", &(Options::new(),)) {
        Err(zbus::Error::MethodError(name, ..)) if name.as_str().ends_with(".NotMounted") => Ok(()),
        other => Ok(other?),
    }
}

/// Unmounts everything on a disk, so it can be taken out or written to.
pub fn unmount_all(disk: &Disk) -> Result<(), Fail> {
    for v in disk.mounted() {
        // Mounted more than once, one Unmount takes off one of them.
        for _ in 0..v.mounts.len() {
            unmount(&v.object)?;
        }
    }
    Ok(())
}

pub fn eject(disk: &Disk) -> Result<(), Fail> {
    unmount_all(disk)?;
    let bus = system()?;
    Ok(proxy(&bus, &disk.drive, "Drive")?.call("Eject", &(Options::new(),))?)
}

pub fn power_off(disk: &Disk) -> Result<(), Fail> {
    unmount_all(disk)?;
    let bus = system()?;
    Ok(proxy(&bus, &disk.drive, "Drive")?.call("PowerOff", &(Options::new(),))?)
}

pub fn set_label(volume: &str, label: &str) -> Result<(), Fail> {
    let bus = system()?;
    Ok(proxy(&bus, volume, "Filesystem")?.call("SetLabel", &(label, Options::new()))?)
}

/// Checks an unmounted filesystem; false when it has errors.
pub fn check(volume: &str) -> Result<bool, Fail> {
    let bus = system()?;
    Ok(proxy(&bus, volume, "Filesystem")?.call("Check", &(Options::new(),))?)
}

/// The filesystems offered when formatting, with the longest name each takes.
pub const FILESYSTEMS: &[(&str, &str, usize)] = &[("exfat", "exFAT", 15), ("vfat", "FAT32", 11), ("ext4", "ext4", 16), ("ntfs", "NTFS", 32)];

/// Which of them this computer has the tools for.
pub fn formats() -> Vec<&'static str> {
    let Ok(bus) = system() else { return Vec::new() };
    let Ok(manager) = proxy(&bus, "/org/freedesktop/UDisks2/Manager", "Manager") else { return Vec::new() };
    FILESYSTEMS.iter().filter(|(id, ..)| manager.call::<_, _, (bool, String)>("CanFormat", &(id,)).is_ok_and(|a| a.0)).map(|f| f.0).collect()
}

/// Which filesystems this computer can check.
pub fn checks() -> Vec<&'static str> {
    let Ok(bus) = system() else { return Vec::new() };
    let Ok(manager) = proxy(&bus, "/org/freedesktop/UDisks2/Manager", "Manager") else { return Vec::new() };
    FILESYSTEMS.iter().filter(|(id, ..)| manager.call::<_, _, (bool, String)>("CanCheck", &(id,)).is_ok_and(|a| a.0)).map(|f| f.0).collect()
}

/// Whether `now` is the drive that was chosen: the same device, behind the same drive, with the
/// same size, model and serial, and the same partitions on it. A stick swapped for another gets
/// the same device name, and two cheap ones of a kind have no serial to tell them apart.
pub fn same(chosen: &Disk, now: &Disk) -> bool {
    let layout = |d: &Disk| (d.table.clone(), d.volumes.iter().map(|v| (v.object.clone(), v.number, v.size, v.fs.clone(), v.label.clone())).collect::<Vec<_>>());
    (&now.object, &now.drive, &now.device, now.size, &now.serial, &now.name) == (&chosen.object, &chosen.drive, &chosen.device, chosen.size, &chosen.serial, &chosen.name) && layout(now) == layout(chosen)
}

/// The disk again, read fresh, only if it's still the one chosen and may still be erased.
pub fn recheck(chosen: &Disk, loops: bool) -> Result<Disk, Fail> {
    let (disks, full) = disks::list();
    if !full {
        return Err(Fail::Gone);
    }
    let now = disks.into_iter().find(|d| d.object == chosen.object).ok_or(Fail::Gone)?;
    if !same(chosen, &now) {
        return Err(Fail::Gone);
    }
    match now.refusal(loops) {
        Some(r) => Err(Fail::Refused(r)),
        None => Ok(now),
    }
}

fn label_options(label: &str) -> Options<'_> {
    let mut o = Options::new();
    if !label.is_empty() {
        o.insert("label", Value::from(label));
    }
    o.insert("update-partition-type", Value::from(true));
    o
}

/// Erases one partition and gives it a new filesystem.
pub fn format_volume(chosen: &Disk, volume: &str, fs: &str, label: &str, loops: bool) -> Result<(), Fail> {
    let disk = recheck(chosen, loops)?;
    let v = disk.volumes.iter().find(|v| v.object == volume).ok_or(Fail::Gone)?;
    for _ in 0..v.mounts.len() {
        unmount(&v.object)?;
    }
    let bus = system()?;
    Ok(proxy(&bus, volume, "Block")?.call("Format", &(fs, label_options(label)))?)
}

/// Erases a whole disk: a new partition table with one partition that fills it.
pub fn format_disk(chosen: &Disk, fs: &str, label: &str, loops: bool) -> Result<(), Fail> {
    let disk = recheck(chosen, loops)?;
    unmount_all(&disk)?;
    let bus = system()?;
    // An MBR table is read by the most cameras and players, but stops at 2 TiB.
    let table = if disk.size < 2 << 40 { "dos" } else { "gpt" };
    proxy(&bus, &disk.object, "Block")?.call::<_, _, ()>("Format", &(table, Options::new()))?;
    let _: zbus::zvariant::OwnedObjectPath = proxy(&bus, &disk.object, "PartitionTable")?.call("CreatePartitionAndFormat", &(1u64 << 20, 0u64, "", "", Options::new(), fs, label_options(label)))?;
    Ok(())
}

/// The whole device, opened for reading and writing by UDisks. It fails while anything on it is
/// mounted or in use, and nothing else can claim it until the file is closed.
pub fn open(disk: &Disk) -> Result<File, Fail> {
    let bus = system()?;
    let mut o = Options::new();
    o.insert("flags", Value::from(libc::O_EXCL));
    let fd: OwnedFd = proxy(&bus, &disk.object, "Block")?.call("OpenDevice", &("rw", o))?;
    Ok(File::from(std::os::fd::OwnedFd::from(fd)))
}

/// Asks UDisks to read the disk's partitions again, after an image replaced them.
pub fn rescan(disk: &Disk) {
    if let Ok(bus) = system()
        && let Ok(block) = proxy(&bus, &disk.object, "Block")
    {
        let _: Result<(), _> = block.call("Rescan", &(Options::new(),));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disks::Volume;

    #[test]
    fn a_swapped_stick_isnt_the_same_drive() {
        let chosen = Disk { object: "/b/sda".into(), drive: "/d/SanDisk_Ultra_123".into(), device: "/dev/sda".into(), size: 32, serial: "123".into(), name: "SanDisk Ultra".into(), ..Disk::default() };
        assert!(same(&chosen, &chosen.clone()));
        assert!(!same(&chosen, &Disk { drive: "/d/SanDisk_Ultra_456".into(), serial: "456".into(), ..chosen.clone() }));
        // Two of the same model with no serial still differ in their drive object or size.
        assert!(!same(&chosen, &Disk { drive: "/d/SanDisk_Ultra".into(), serial: String::new(), ..chosen.clone() }));
        assert!(!same(&chosen, &Disk { size: 64, ..chosen.clone() }));
        // Two of a kind with no serial at all: what's on them tells them apart.
        let photos = Disk { volumes: vec![Volume { object: "/b/sda1".into(), number: 1, size: 30, fs: "vfat".into(), label: "PHOTOS".into(), ..Volume::default() }], ..chosen.clone() };
        assert!(same(&photos, &Disk { volumes: vec![Volume { mounts: vec!["/run/media/sam/PHOTOS".into()], ..photos.volumes[0].clone() }], ..photos.clone() }));
        assert!(!same(&photos, &Disk { volumes: vec![Volume { label: "THESIS".into(), ..photos.volumes[0].clone() }], ..photos.clone() }));
        assert!(!same(&photos, &chosen));
    }

    #[test]
    fn unplugging_reads_as_gone_and_a_failing_drive_as_io() {
        let os = |n| Fail::from(std::io::Error::from_raw_os_error(n));
        assert_eq!(os(libc::ENODEV), Fail::Gone);
        assert_eq!(os(libc::ENXIO), Fail::Gone);
        assert_eq!(os(libc::EIO), Fail::Io);
        assert_eq!(os(libc::ENOSPC), Fail::TooBig);
    }
}
