//! Writing an image to a drive: check the image against its SHA256, unpack it as it's written,
//! sync, then read the drive back and compare. Runs off the window's thread.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use sha2::{Digest, Sha256};

use crate::disks::Disk;
use crate::ops::{self, Fail};

const CHUNK: usize = 4 << 20;
/// How often what was written is pushed to the drive, so the progress shown is the drive's.
const SYNC_EVERY: u64 = 32 << 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Checking,
    Writing,
    Verifying,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Progress {
    pub phase: Phase,
    /// How far through this phase: 0 to 1.
    pub fraction: f32,
    /// Bytes read from the image (checking) or moved to or from the drive.
    pub bytes: u64,
    /// Bytes a second, over the phase so far.
    pub speed: f64,
}

#[derive(Clone, Debug)]
pub struct Job {
    pub image: PathBuf,
    /// The SHA256 the image file should have, "" for none.
    pub sha256: String,
    pub verify: bool,
}

/// Whether `text` can be a SHA256: 64 hex digits.
pub fn is_sha256(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The program that unpacks the image, from the way it starts.
fn unpacker(image: &Path) -> Result<Option<&'static [&'static str]>, Fail> {
    let mut head = Vec::new();
    File::open(image)?.take(6).read_to_end(&mut head)?;
    Ok(if head.starts_with(b"\xfd7zXZ\0") {
        Some(&["xz", "-dc"])
    } else if head.starts_with(b"\x28\xb5\x2f\xfd") {
        Some(&["zstd", "-dc", "--long=31"])
    } else if head.starts_with(b"\x1f\x8b") {
        Some(&["gzip", "-dc"])
    } else if head.starts_with(b"BZh") || head.starts_with(b"PK\x03\x04") || head.starts_with(b"7z\xbc\xaf") {
        return Err(Fail::Packed);
    } else {
        None
    })
}

struct Meter<'a> {
    phase: Phase,
    total: u64,
    started: Instant,
    told: Instant,
    report: &'a mut dyn FnMut(Progress),
}

impl<'a> Meter<'a> {
    fn new(phase: Phase, total: u64, report: &'a mut dyn FnMut(Progress)) -> Meter<'a> {
        report(Progress { phase, ..Progress::default() });
        Meter { phase, total, started: Instant::now(), told: Instant::now(), report }
    }

    /// `of` is how far through the total; `bytes` is what's shown and timed.
    fn at(&mut self, of: u64, bytes: u64) {
        if self.told.elapsed().as_millis() < 100 && of < self.total {
            return;
        }
        self.told = Instant::now();
        let fraction = if self.total == 0 { 0.0 } else { (of as f64 / self.total as f64).min(1.0) as f32 };
        let speed = bytes as f64 / self.started.elapsed().as_secs_f64().max(0.001);
        (self.report)(Progress { phase: self.phase, fraction, bytes, speed });
    }
}

fn stopped(cancel: &AtomicBool) -> Result<(), Fail> {
    if cancel.load(Ordering::Relaxed) { Err(Fail::Cancelled) } else { Ok(()) }
}

/// Reads until `buf` is full or the source ends.
fn fill(source: &mut dyn Read, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match source.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(got) => n += got,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Compares the image file, as downloaded, with the SHA256 its makers publish.
pub fn check_image(image: &Path, expected: &str, cancel: &AtomicBool, report: &mut dyn FnMut(Progress)) -> Result<(), Fail> {
    let mut file = File::open(image)?;
    let mut meter = Meter::new(Phase::Checking, file.metadata()?.len(), report);
    let (mut buf, mut hash, mut done) = (vec![0; CHUNK], Sha256::new(), 0u64);
    loop {
        stopped(cancel)?;
        let n = fill(&mut file, &mut buf)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
        done += n as u64;
        meter.at(done, done);
    }
    if hex(&hash.finalize()).eq_ignore_ascii_case(expected) { Ok(()) } else { Err(Fail::Checksum) }
}

/// The image's bytes as they go on the drive.
struct Source {
    reader: Box<dyn Read>,
    child: Option<Child>,
    /// The thread that feeds the file to the unpacker.
    feeder: Option<std::thread::JoinHandle<std::io::Result<u64>>>,
    /// Bytes of the image file used so far, which is what the progress can be measured by.
    used: Arc<AtomicU64>,
    /// The SHA-256 of the image file's bytes as they were read, to catch a file that changed
    /// after it was checked.
    read: Arc<Mutex<Sha256>>,
}

/// The image file, counted and hashed as it's read.
struct Counted {
    file: File,
    used: Arc<AtomicU64>,
    read: Arc<Mutex<Sha256>>,
}

impl Read for Counted {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.file.read(buf)?;
        self.used.fetch_add(n as u64, Ordering::Relaxed);
        self.read.lock().unwrap_or_else(|e| e.into_inner()).update(&buf[..n]);
        Ok(n)
    }
}

impl Source {
    fn open(image: &Path) -> Result<Source, Fail> {
        let (used, read) = (Arc::new(AtomicU64::new(0)), Arc::new(Mutex::new(Sha256::new())));
        let mut file = Counted { file: File::open(image)?, used: used.clone(), read: read.clone() };
        let Some(cmd) = unpacker(image)? else { return Ok(Source { reader: Box::new(file), child: None, feeder: None, used, read }) };
        let mut child = Command::new(cmd[0]).args(&cmd[1..]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| Fail::Other(format!("{}: {e}", cmd[0])))?;
        let (Some(mut input), Some(output)) = (child.stdin.take(), child.stdout.take()) else { return Err(Fail::Corrupt) };
        // Ends when the file does, or when the unpacker goes away.
        let feeder = std::thread::spawn(move || std::io::copy(&mut file, &mut input));
        Ok(Source { reader: Box::new(output), child: Some(child), feeder: Some(feeder), used, read })
    }

    /// After the last byte: whether the unpacker finished without complaint, and the SHA-256
    /// of the whole image file as it was read.
    fn finish(mut self) -> Result<[u8; 32], Fail> {
        if let Some(mut child) = self.child.take()
            && !child.wait()?.success()
        {
            return Err(Fail::Corrupt);
        }
        // The unpacker stopped before the end of the file: something after the image.
        if let Some(feeder) = self.feeder.take()
            && !feeder.join().is_ok_and(|copied| copied.is_ok())
        {
            return Err(Fail::Corrupt);
        }
        let read = std::mem::take(&mut *self.read.lock().unwrap_or_else(|e| e.into_inner()));
        Ok(read.finalize().into())
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// How big a packed image is unpacked, when its format says: xz's index, zstd's frame headers.
/// A file they can't walk to its end is cut off or damaged, and is refused here, before the
/// drive is touched.
fn unpacked_size(image: &Path, unpacker: &str) -> Result<Option<u64>, Fail> {
    let out = |cmd: &str, args: &[&str]| match Command::new(cmd).args(args).arg(image).stdin(Stdio::null()).stderr(Stdio::null()).output() {
        Ok(o) if o.status.success() => Ok(Some(String::from_utf8_lossy(&o.stdout).into_owned())),
        Ok(_) => Err(Fail::Corrupt),
        // The program is missing, which the write itself reports.
        Err(_) => Ok(None),
    };
    Ok(match unpacker {
        "xz" => out("xz", &["--robot", "--list"])?.and_then(|text| text.lines().find(|l| l.starts_with("totals\t"))?.split('\t').nth(4)?.parse().ok()),
        "zstd" => out("zstd", &["-l", "-v"])?.and_then(|text| {
            let line = text.lines().find(|l| l.trim_start().starts_with("Decompressed Size:"))?;
            line.rsplit_once('(')?.1.split_whitespace().next()?.parse().ok()
        }),
        _ => None,
    })
}

/// Writes the image to the start of `dest`, which holds `capacity` bytes. Gives how many bytes
/// went on it, their SHA256, and the SHA-256 of the image file as it was read.
pub fn write(image: &Path, dest: &mut File, capacity: u64, cancel: &AtomicBool, report: &mut dyn FnMut(Progress)) -> Result<(u64, [u8; 32], [u8; 32]), Fail> {
    let file_size = std::fs::metadata(image)?.len();
    // Refused before anything is erased, when the size is known up front.
    let size = match unpacker(image)? {
        None => Some(file_size),
        Some(cmd) => unpacked_size(image, cmd[0])?,
    };
    if size.is_some_and(|s| s > capacity) {
        return Err(Fail::TooBig);
    }
    let mut source = Source::open(image)?;
    let mut meter = Meter::new(Phase::Writing, file_size, report);
    let (mut buf, mut hash, mut done, mut synced) = (vec![0; CHUNK], Sha256::new(), 0u64, 0u64);
    dest.seek(SeekFrom::Start(0))?;
    loop {
        stopped(cancel)?;
        let n = fill(&mut source.reader, &mut buf)?;
        if n == 0 {
            break;
        }
        if done + n as u64 > capacity {
            return Err(Fail::TooBig);
        }
        dest.write_all(&buf[..n])?;
        hash.update(&buf[..n]);
        done += n as u64;
        if done - synced >= SYNC_EVERY {
            dest.sync_data()?;
            synced = done;
        }
        meter.at(source.used.load(Ordering::Relaxed), done);
    }
    let read = source.finish()?;
    dest.sync_all()?;
    Ok((done, hash.finalize().into(), read))
}

/// Reads back the first `len` bytes of `dest` and compares their SHA256.
pub fn verify(dest: &mut File, len: u64, expected: &[u8; 32], cancel: &AtomicBool, report: &mut dyn FnMut(Progress)) -> Result<(), Fail> {
    // Forget the cached copy, so the bytes come from the drive.
    // SAFETY: advice about a file that's open for as long as `dest` lives.
    unsafe { libc::posix_fadvise(dest.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED) };
    let mut meter = Meter::new(Phase::Verifying, len, report);
    let (mut buf, mut hash, mut done) = (vec![0; CHUNK], Sha256::new(), 0u64);
    dest.seek(SeekFrom::Start(0))?;
    while done < len {
        stopped(cancel)?;
        let want = (len - done).min(CHUNK as u64) as usize;
        let n = fill(dest, &mut buf[..want])?;
        if n == 0 {
            return Err(Fail::Differs);
        }
        hash.update(&buf[..n]);
        done += n as u64;
        meter.at(done, done);
    }
    if hash.finalize().as_slice() == expected { Ok(()) } else { Err(Fail::Differs) }
}

/// Whether the image is kept on one of `disk`'s mounted filesystems.
pub fn on_disk(image: &Path, disk: &Disk) -> bool {
    let real = std::fs::canonicalize(image).unwrap_or_else(|_| image.to_path_buf());
    disk.mounted().flat_map(|v| &v.mounts).any(|m| real.starts_with(m))
}

/// The whole job on a real drive. Gives how many bytes are on it.
pub fn flash(job: &Job, chosen: &Disk, loops: bool, cancel: &AtomicBool, report: &mut dyn FnMut(Progress)) -> Result<u64, Fail> {
    let meta = std::fs::metadata(&job.image)?;
    if !meta.is_file() || meta.file_type().is_block_device() {
        return Err(Fail::Other(job.image.display().to_string()));
    }
    unpacker(&job.image)?;
    if !job.sha256.is_empty() {
        check_image(&job.image, &job.sha256, cancel, report)?;
    }
    // After the check, which can take minutes: the drive may have been swapped.
    let disk = ops::recheck(chosen, loops)?;
    if on_disk(&job.image, &disk) {
        return Err(Fail::ImageOnTarget);
    }
    stopped(cancel)?;
    ops::unmount_all(&disk)?;
    let mut dest = ops::open(&disk)?;
    // With the device held, read it once more: the very drive confirmed, and nothing on it in
    // use. A stick swapped since the check gets the same device name and number.
    let now = ops::recheck(chosen, loops)?;
    let opened = dest.metadata()?;
    let size = dest.seek(SeekFrom::End(0))?;
    let number = std::fs::metadata(&now.device).map(|m| m.rdev())?;
    if !opened.file_type().is_block_device() || opened.rdev() != number || size != now.size || now.mounted().next().is_some() {
        return Err(Fail::Gone);
    }
    let result = write(&job.image, &mut dest, size, cancel, report).and_then(|(len, hash, read)| {
        if !job.sha256.is_empty() && !hex(&read).eq_ignore_ascii_case(&job.sha256) {
            return Err(Fail::Changed);
        }
        if job.verify {
            verify(&mut dest, len, &hash, cancel, report)?;
        }
        Ok(len)
    });
    drop(dest);
    ops::rescan(&disk);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("diskjockey-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn data() -> Vec<u8> {
        (0..9_000_000u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect()
    }

    fn drive(dir: &Path, len: u64) -> File {
        let f = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(dir.join("drive")).unwrap();
        f.set_len(len).unwrap();
        f
    }

    #[test]
    fn writes_plain_and_packed_images_and_reads_them_back() {
        let dir = scratch("write");
        let plain = dir.join("a.img");
        std::fs::write(&plain, data()).unwrap();
        let mut images = vec![plain.clone()];
        for (cmd, ext) in [("xz", "xz"), ("zstd", "zst"), ("gzip", "gz")] {
            let out = dir.join(format!("a.img.{ext}"));
            let status = Command::new(cmd).args(["-q", "-c"]).arg(&plain).stdout(File::create(&out).unwrap()).status();
            if status.is_ok_and(|s| s.success()) {
                images.push(out);
            }
        }
        let cancel = AtomicBool::new(false);
        for image in images {
            let mut dest = drive(&dir, 16 << 20);
            let (len, hash, _) = write(&image, &mut dest, 16 << 20, &cancel, &mut |_| {}).unwrap();
            assert_eq!(len, data().len() as u64, "{image:?}");
            verify(&mut dest, len, &hash, &cancel, &mut |_| {}).unwrap();
            assert_eq!(std::fs::read(dir.join("drive")).unwrap()[..data().len()], data()[..]);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn refuses_what_wont_fit_and_notices_a_changed_byte() {
        let dir = scratch("refuse");
        let image = dir.join("a.img");
        std::fs::write(&image, data()).unwrap();
        let cancel = AtomicBool::new(false);
        let mut dest = drive(&dir, 1 << 20);
        assert_eq!(write(&image, &mut dest, 1 << 20, &cancel, &mut |_| {}), Err(Fail::TooBig));
        let mut dest = drive(&dir, 16 << 20);
        let (len, hash, _) = write(&image, &mut dest, 16 << 20, &cancel, &mut |_| {}).unwrap();
        dest.seek(SeekFrom::Start(5_000_000)).unwrap();
        dest.write_all(b"changed").unwrap();
        assert_eq!(verify(&mut dest, len, &hash, &cancel, &mut |_| {}), Err(Fail::Differs));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_packed_image_too_big_for_the_drive_is_refused_before_writing() {
        let dir = scratch("packed-big");
        let plain = dir.join("a.img");
        std::fs::write(&plain, data()).unwrap();
        let cancel = AtomicBool::new(false);
        for (cmd, ext) in [("xz", "xz"), ("zstd", "zst")] {
            let image = dir.join(format!("a.img.{ext}"));
            if !Command::new(cmd).args(["-q", "-c"]).arg(&plain).stdout(File::create(&image).unwrap()).status().is_ok_and(|s| s.success()) {
                continue;
            }
            assert_eq!(unpacked_size(&image, cmd), Ok(Some(data().len() as u64)), "{cmd}");
            let mut dest = drive(&dir, 1 << 20);
            std::fs::write(dir.join("drive"), vec![7u8; 1 << 20]).unwrap();
            assert_eq!(write(&image, &mut dest, 1 << 20, &cancel, &mut |_| {}), Err(Fail::TooBig), "{cmd}");
            assert!(std::fs::read(dir.join("drive")).unwrap().iter().all(|b| *b == 7), "{cmd} wrote before refusing");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn hashes_the_image_file_as_its_read() {
        let dir = scratch("read-hash");
        let plain = dir.join("a.img");
        std::fs::write(&plain, data()).unwrap();
        let packed = dir.join("a.img.xz");
        let _ = Command::new("xz").args(["-q", "-c"]).arg(&plain).stdout(File::create(&packed).unwrap()).status();
        let cancel = AtomicBool::new(false);
        for image in [plain, packed] {
            let mut dest = drive(&dir, 16 << 20);
            let (_, _, read) = write(&image, &mut dest, 16 << 20, &cancel, &mut |_| {}).unwrap();
            assert_eq!(read.as_slice(), Sha256::digest(std::fs::read(&image).unwrap()).as_slice(), "{image:?}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_packed_image_cut_short_is_corrupt() {
        let dir = scratch("cut");
        let plain = dir.join("a.img");
        std::fs::write(&plain, data()).unwrap();
        let cancel = AtomicBool::new(false);
        for (cmd, ext) in [("xz", "xz"), ("zstd", "zst"), ("gzip", "gz")] {
            let image = dir.join(format!("a.img.{ext}"));
            if !Command::new(cmd).args(["-q", "-c"]).arg(&plain).stdout(File::create(&image).unwrap()).status().is_ok_and(|s| s.success()) {
                continue;
            }
            let whole = std::fs::read(&image).unwrap();
            std::fs::write(&image, &whole[..whole.len() / 2]).unwrap();
            let mut dest = drive(&dir, 16 << 20);
            std::fs::write(dir.join("drive"), vec![7u8; 16 << 20]).unwrap();
            assert_eq!(write(&image, &mut dest, 16 << 20, &cancel, &mut |_| {}).map(|w| w.0), Err(Fail::Corrupt), "{cmd}");
            let mut junk = whole.clone();
            junk.extend_from_slice(b"not part of the image");
            std::fs::write(&image, &junk).unwrap();
            assert_eq!(write(&image, &mut dest, 16 << 20, &cancel, &mut |_| {}).map(|w| w.0), Err(Fail::Corrupt), "{cmd} with junk after it");
            // xz and zstd say so before the drive is touched; a gzip only as it runs out.
            if cmd != "gzip" {
                assert!(std::fs::read(dir.join("drive")).unwrap().iter().all(|b| *b == 7), "{cmd} wrote before refusing");
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_broken_packed_image_and_a_zip_are_refused() {
        let dir = scratch("broken");
        let image = dir.join("a.img.xz");
        std::fs::write(&image, b"\xfd7zXZ\0not really").unwrap();
        let cancel = AtomicBool::new(false);
        let mut dest = drive(&dir, 1 << 20);
        assert_eq!(write(&image, &mut dest, 1 << 20, &cancel, &mut |_| {}), Err(Fail::Corrupt));
        std::fs::write(&image, b"PK\x03\x04zip").unwrap();
        assert_eq!(write(&image, &mut dest, 1 << 20, &cancel, &mut |_| {}), Err(Fail::Packed));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn checks_a_sha256() {
        let dir = scratch("sum");
        let image = dir.join("a.iso");
        std::fs::write(&image, b"abc").unwrap();
        let cancel = AtomicBool::new(false);
        let sum = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(is_sha256(sum));
        assert_eq!(check_image(&image, &sum.to_uppercase(), &cancel, &mut |_| {}), Ok(()));
        assert_eq!(check_image(&image, &"0".repeat(64), &cancel, &mut |_| {}), Err(Fail::Checksum));
        cancel.store(true, Ordering::Relaxed);
        assert_eq!(check_image(&image, sum, &cancel, &mut |_| {}), Err(Fail::Cancelled));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
