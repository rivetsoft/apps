//! Archives, with no user interface: what is in one, compressing and extracting, using the
//! archive tools the system already has (zip/unzip, tar with gzip/xz/zstd, 7z, unrar). Rivet Files'
//! Compress and Extract and Rivet Vice's window both work through this, so they open and make
//! the same things. Everything here runs a program and waits: call it from a thread, and set
//! the stop flag to end it early (it then fails with "Cancelled").

#![forbid(unsafe_code)]

rivet_i18n::catalog!("rivet-archive");

use rivet_i18n::t;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

mod list;
pub use list::{Entry, extract_some, extract_some_within, list};

/// How much an archive may unpack to before the person is asked: a few bytes can say they
/// are any size, or hold more files than a disk has room to name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limit {
    /// Bytes, unpacked.
    pub bytes: u64,
    /// Files and folders.
    pub files: u64,
}

impl Limit {
    /// What Rivet's apps hold an archive to until the person says to go on.
    pub const USUAL: Limit = Limit { bytes: 10_000_000_000, files: 100_000 };
    /// No limit: the person was asked and said to go on.
    pub const NONE: Limit = Limit { bytes: u64::MAX, files: u64::MAX };

    fn passed(self, bytes: u64, files: u64) -> bool {
        bytes > self.bytes || files > self.files
    }

    /// Whether what `list` found in an archive, or the part of it under `paths`, is over.
    pub fn passed_by(self, entries: &[Entry], paths: Option<&[String]>) -> bool {
        let picked = |e: &&Entry| paths.is_none_or(|ps| ps.iter().any(|p| e.path == *p || (e.path.len() > p.len() && e.path.starts_with(p.as_str()) && e.path.as_bytes()[p.len()] == b'/')));
        let (mut bytes, mut files) = (0u64, 0u64);
        for e in entries.iter().filter(picked) {
            bytes = bytes.saturating_add(e.size);
            files += 1;
        }
        self.passed(bytes, files)
    }

    /// Whether what is in `dir` now is over. Links are counted, never followed.
    fn passed_in(self, dir: &Path) -> bool {
        let (mut bytes, mut files) = (0u64, 0u64);
        let mut todo = vec![dir.to_path_buf()];
        while let Some(d) = todo.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                let Ok(meta) = e.metadata() else { continue };
                files += 1;
                if meta.is_dir() {
                    todo.push(e.path());
                } else if meta.is_file() {
                    bytes = bytes.saturating_add(meta.len());
                }
                if self.passed(bytes, files) {
                    return true;
                }
            }
        }
        false
    }
}

/// Whether listing this archive reads only its table of contents: a zip, 7z or rar. A tar is
/// read from end to end to list it, so it is only watched while it unpacks.
pub(crate) fn lists_quickly(archive: &Path) -> bool {
    let name = archive.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    matches!(archive_ext(&name), Some(".zip" | ".jar" | ".7z" | ".rar"))
}

/// The error (like "Cancelled") when an archive unpacks to more than its [`Limit`]: nothing
/// is left behind, and the app asks before extracting it again without one.
pub const OVER_LIMIT: &str = "OverLimit";

/// The question to ask before extracting `name` past the usual limit: its title, the line
/// under it and the button that goes on.
pub fn past_limit_question(name: &str) -> (String, String, String) {
    let limit = Limit::USUAL;
    (t!("past-limit-title", name = name), t!("past-limit-line", size = rivet_i18n::fmt::size(limit.bytes), files = rivet_i18n::fmt::integer(limit.files as i64)), t!("past-limit-yes").into())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Zip,
    TarGz,
    TarXz,
    TarZst,
    SevenZ,
}

impl Format {
    pub const ALL: [Format; 5] = [Format::Zip, Format::TarGz, Format::TarXz, Format::TarZst, Format::SevenZ];

    pub fn ext(self) -> &'static str {
        match self {
            Format::Zip => ".zip",
            Format::TarGz => ".tar.gz",
            Format::TarXz => ".tar.xz",
            Format::TarZst => ".tar.zst",
            Format::SevenZ => ".7z",
        }
    }

    /// A short hint shown under the choice.
    pub fn hint(self) -> &'static str {
        match self {
            Format::Zip => t!("hint-zip"),
            Format::TarGz => t!("hint-tar-gz"),
            Format::TarXz => t!("hint-tar-xz"),
            Format::TarZst => t!("hint-tar-zst"),
            Format::SevenZ => t!("hint-7z"),
        }
    }

    pub fn available(self) -> bool {
        match self {
            Format::Zip => has("zip"),
            Format::TarGz => has("tar") && has("gzip"),
            Format::TarXz => has("tar") && has("xz"),
            Format::TarZst => has("tar") && has("zstd"),
            Format::SevenZ => seven_zip().is_some(),
        }
    }

    pub fn from_id(id: &str) -> Format {
        Format::ALL.into_iter().find(|f| f.ext().trim_start_matches('.') == id).unwrap_or(Format::Zip)
    }
}

/// Whether a program is on the path.
pub fn has(bin: &str) -> bool {
    std::env::var_os("PATH").map(|p| std::env::split_paths(&p).any(|d| d.join(bin).is_file())).unwrap_or(false)
}

pub(crate) fn seven_zip() -> Option<&'static str> {
    ["7z", "7zz", "7za"].into_iter().find(|b| has(b))
}

/// The archive endings Rivet can open, longest first so ".tar.gz" wins over ".gz".
const ARCHIVE_EXTS: &[&str] = &[".tar.gz", ".tar.xz", ".tar.bz2", ".tar.zst", ".tar.lz", ".tar.lzma", ".tar.z", ".tgz", ".txz", ".tbz", ".tbz2", ".tzst", ".tar", ".zip", ".jar", ".7z", ".rar", ".gz", ".xz", ".bz2", ".zst", ".lz", ".lzma", ".iso", ".cab", ".deb", ".rpm"];

/// The archive ending of a file name, if it is an archive.
pub fn archive_ext(name: &str) -> Option<&'static str> {
    let lower = name.to_lowercase();
    ARCHIVE_EXTS.iter().copied().find(|e| lower.ends_with(e) && lower.len() > e.len())
}

/// Comic book endings and the kind of archive each one is.
const COMIC_EXTS: &[(&str, &str)] = &[(".cbz", ".zip"), (".cbr", ".rar"), (".cb7", ".7z"), (".cbt", ".tar")];

/// The archive ending to read a file as: its own, or for a comic book the kind of archive it is.
pub(crate) fn read_as(name: &str) -> Option<&'static str> {
    let lower = name.to_lowercase();
    archive_ext(&lower).or_else(|| COMIC_EXTS.iter().find(|(c, _)| lower.ends_with(c) && lower.len() > c.len()).map(|(_, e)| *e))
}

/// What to say when no installed tool opens this kind of archive.
pub(crate) fn missing_tool(ext: &str) -> String {
    match ext {
        ".rar" => t!("needs-unrar").into(),
        ".7z" => t!("needs-7zip").into(),
        _ => t!("no-tool").into(),
    }
}

/// Whether a file name has an archive ending (no disk access).
pub fn is_archive_name(name: &str) -> bool {
    archive_ext(name).is_some()
}

pub fn is_archive(path: &Path) -> bool {
    path.is_file() && path.file_name().and_then(|n| n.to_str()).and_then(archive_ext).is_some()
}

/// "photos.tar.gz" → "photos", "Story.cbr" → "Story".
pub fn stem(path: &Path) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let cut = archive_ext(&name).map(str::len).or_else(|| read_as(&name).and(Some(4)));
    match cut {
        Some(n) => name[..name.len() - n].to_string(),
        None => name,
    }
}

/// A suggested archive name (without ending) for these items.
pub fn suggest_name(paths: &[PathBuf]) -> String {
    match paths {
        [one] => {
            let name = one.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if one.is_dir() { name } else { one.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or(name) }
        }
        _ => paths.first().and_then(|p| p.parent()).and_then(|d| d.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| t!("archive-name").into()),
    }
}

/// Run a tool, stopping it if the operation is cancelled. Errors carry the tool's message.
pub(crate) fn run(cmd: Command, cancel: &AtomicBool) -> Result<(), String> {
    run_within(cmd, cancel, None)
}

/// The same, ending the tool with [`OVER_LIMIT`] once the folder it unpacks into holds more
/// than the limit: looked at twice a second, so what an archive says of itself isn't trusted.
pub(crate) fn run_within(mut cmd: Command, cancel: &AtomicBool, watch: Option<(&Path, Limit)>) -> Result<(), String> {
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| t!("tool-wont-start", error = e.to_string()))?;
    let stderr = child.stderr.take();
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(mut e) = stderr {
            use std::io::Read;
            let _ = e.read_to_string(&mut s);
        }
        s
    });
    let mut turn = 0u32;
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            let msg = reader.join().unwrap_or_default();
            // It may have finished between two looks.
            if let Some((dir, limit)) = watch
                && limit != Limit::NONE
                && limit.passed_in(dir)
            {
                return Err(OVER_LIMIT.into());
            }
            if status.success() {
                return Ok(());
            }
            let line = msg.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or(t!("tool-failed")).to_string();
            return Err(line);
        }
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Cancelled".into());
        }
        turn += 1;
        if turn % 10 == 0
            && let Some((dir, limit)) = watch
            && limit != Limit::NONE
            && limit.passed_in(dir)
        {
            let _ = child.kill();
            let _ = child.wait();
            return Err(OVER_LIMIT.into());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Make `archive` from `sources` (all in one folder).
pub fn compress(sources: &[PathBuf], archive: &Path, format: Format, cancel: &AtomicBool) -> Result<(), String> {
    let dir = sources.first().and_then(|p| p.parent()).ok_or(t!("nothing-to-compress"))?;
    let names: Vec<String> = sources.iter().filter_map(|p| p.file_name()).map(|n| n.to_string_lossy().to_string()).collect();
    let mut cmd;
    match format {
        Format::Zip => {
            cmd = Command::new("zip");
            cmd.args(["-r", "-q", "-y"]).arg(archive).arg("--").args(&names);
        }
        Format::SevenZ => {
            cmd = Command::new(seven_zip().ok_or("7-Zip is not installed")?);
            cmd.args(["a", "-bd", "-y"]).arg(archive).arg("--").args(&names);
        }
        Format::TarGz | Format::TarXz | Format::TarZst => {
            cmd = Command::new("tar");
            let flag = match format {
                Format::TarGz => "--gzip",
                Format::TarXz => "--xz",
                _ => "--zstd",
            };
            cmd.args([flag, "-cf"]).arg(archive).arg("--").args(&names);
        }
    }
    cmd.current_dir(dir);
    let r = run(cmd, cancel);
    if r.is_err() {
        let _ = std::fs::remove_file(archive);
    }
    r
}

/// Whether `add` can put more into this archive: zip, 7z and a plain tar can take more in place.
/// A compressed tar would have to be made again from the start, so it can't yet.
pub fn can_add(archive: &Path) -> bool {
    let name = archive.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    match archive_ext(&name) {
        Some(".zip" | ".jar") => has("zip"),
        Some(".7z") => seven_zip().is_some(),
        Some(".tar") => has("tar"),
        _ => false,
    }
}

/// A name for `name` in the archive folder `folder` ("" at its top) that none of `existing`
/// (paths in the archive) has: its own, else with a number after it, as [`free_name`] does.
pub fn free_name_in(existing: &[String], folder: &str, name: &str, dir: bool) -> String {
    let at = |n: &str| if folder.is_empty() { n.to_string() } else { format!("{folder}/{n}") };
    let taken = |n: &str| existing.iter().any(|e| *e == at(n));
    if !taken(name) {
        return name.to_string();
    }
    let (stem, ext) = match archive_ext(name) {
        Some(e) => name.split_at(name.len() - e.len()),
        None if dir => (name, ""),
        None => name.rfind('.').filter(|i| *i > 0).map_or((name, ""), |i| name.split_at(i)),
    };
    (2..).map(|i| format!("{stem} {i}{ext}")).find(|n| !taken(n)).unwrap_or_else(|| name.to_string())
}

/// Put `sources` into `archive`, inside its folder `folder` ("" for its top). `existing` is
/// what the archive holds now (from [`list`]): nothing in it is written over, and a name that
/// is taken gets a number after it. Returns the paths added, as they are in the archive.
pub fn add(archive: &Path, sources: &[PathBuf], folder: &str, existing: &[String], cancel: &AtomicBool) -> Result<Vec<String>, String> {
    if !can_add(archive) {
        return Err(t!("cant-add").into());
    }
    let archive = std::path::absolute(archive).map_err(|e| e.to_string())?;
    // The folder comes from the archive's own list: one that climbs out of it is no place in it.
    if folder.starts_with('/') || folder.split('/').any(|part| part == "..") {
        return Err(t!("cant-add").into());
    }
    // A folder laid out as the archive will be, of links to the sources: each tool follows
    // them, so what is stored is the files themselves, at the right place and name.
    let stage = private_dir(&std::env::temp_dir(), ".rivet-add").map_err(|e| e.to_string())?;
    let result = (|| {
        let inner = stage.join(folder);
        std::fs::create_dir_all(&inner).map_err(|e| e.to_string())?;
        let mut taken = existing.to_vec();
        let mut added = Vec::new();
        for src in sources {
            let src = std::path::absolute(src).map_err(|e| e.to_string())?;
            let name = src.file_name().map(|n| n.to_string_lossy().to_string()).ok_or(t!("nothing-to-add"))?;
            let name = free_name_in(&taken, folder, &name, src.is_dir());
            std::os::unix::fs::symlink(&src, inner.join(&name)).map_err(|e| e.to_string())?;
            let path = if folder.is_empty() { name } else { format!("{folder}/{name}") };
            taken.push(path.clone());
            added.push(path);
        }
        let lower = archive.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        let mut cmd = match archive_ext(&lower) {
            Some(".7z") => {
                let mut c = Command::new(seven_zip().ok_or("7-Zip is not installed")?);
                c.args(["a", "-bd", "-y"]);
                c
            }
            Some(".tar") => {
                let mut c = Command::new("tar");
                c.args(["-rhf"]);
                c
            }
            _ => {
                let mut c = Command::new("zip");
                c.args(["-r", "-q"]);
                c
            }
        };
        cmd.arg(&archive).arg("--").args(&added).current_dir(&stage);
        run(cmd, cancel)?;
        Ok(added)
    })();
    let _ = std::fs::remove_dir_all(&stage);
    result
}

/// A new folder in `base` that only this person can look in. Made, never taken over: a folder
/// or a link someone else left under the name (in /tmp, say) is passed by for another name.
fn private_dir(base: &Path, tag: &str) -> std::io::Result<PathBuf> {
    use std::os::unix::fs::DirBuilderExt;
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0);
    let mut last = None;
    for i in 0..16u32 {
        let dir = base.join(format!("{tag}-{}-{}", std::process::id(), nanos.wrapping_add(i)));
        match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => last = Some(e),
            Err(e) => return Err(e),
        }
    }
    Err(last.unwrap_or_else(|| std::io::Error::other("no free name")))
}

/// Unpack `archive` into `into`. Like most file managers: an archive with a single
/// top-level item puts just that item there; anything else gets its own folder
/// named after the archive. Returns what was made. `free` gives a name that isn't taken, in a
/// folder, for something that would land on one that is (`free_name` is the plain one).
pub fn extract(archive: &Path, into: &Path, cancel: &AtomicBool, free: &dyn Fn(&Path, &Path) -> PathBuf) -> Result<PathBuf, String> {
    extract_within(archive, into, Limit::NONE, cancel, free)
}

/// [`extract`], held to a limit: an archive that says it unpacks to more, or does, fails
/// with [`OVER_LIMIT`] and leaves nothing behind.
pub fn extract_within(archive: &Path, into: &Path, limit: Limit, cancel: &AtomicBool, free: &dyn Fn(&Path, &Path) -> PathBuf) -> Result<PathBuf, String> {
    let archive = &whole_path(archive);
    // What it says of itself first, so the question comes before the disk fills.
    if limit != Limit::NONE
        && lists_quickly(archive)
        && let Ok(entries) = list(archive, cancel)
        && limit.passed_by(&entries, None)
    {
        return Err(OVER_LIMIT.into());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("Cancelled".into());
    }
    let name = archive.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let ext = read_as(&name).ok_or(t!("not-an-archive"))?;
    let tmp = scratch_in(into);
    std::fs::create_dir_all(&tmp).map_err(|e| t!("cant-write-here", error = e.to_string()))?;
    let result = (|| {
        let single_stream = matches!(ext, ".gz" | ".xz" | ".bz2" | ".zst" | ".lz" | ".lzma");
        if single_stream {
            // A single compressed file (not a tar): decompress it to a file.
            let tool = match ext {
                ".gz" => "gzip",
                ".xz" | ".lzma" => "xz",
                ".bz2" => "bzip2",
                ".zst" => "zstd",
                _ => "lzip",
            };
            let out = tmp.join(stem(archive));
            let file = std::fs::File::create(&out).map_err(|e| e.to_string())?;
            let mut cmd = Command::new(tool);
            cmd.arg("-dc").arg(archive).stdout(file).stdin(Stdio::null()).stderr(Stdio::null());
            let mut child = cmd.spawn().map_err(|e| t!("program-wont-start", program = tool, error = e.to_string()))?;
            // Watched like the other tools: a few bytes can unpack to more than the disk
            // holds, and stopping has to end that.
            loop {
                if cancel.load(Ordering::Relaxed) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("Cancelled".into());
                }
                let over = || std::fs::metadata(&out).is_ok_and(|m| m.len() > limit.bytes);
                if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                    return if over() {
                        Err(OVER_LIMIT.into())
                    } else if status.success() {
                        Ok(())
                    } else {
                        Err(t!("program-cant-read", program = tool))
                    };
                }
                if over() {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(OVER_LIMIT.into());
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        let is_tar = ext.starts_with(".tar") || matches!(ext, ".tgz" | ".txz" | ".tbz" | ".tbz2" | ".tzst");
        let mut cmd;
        if is_tar && has("tar") {
            cmd = Command::new("tar");
            cmd.arg("-xf").arg(archive).arg("-C").arg(&tmp);
        } else if matches!(ext, ".zip" | ".jar") && has("unzip") {
            cmd = Command::new("unzip");
            cmd.args(["-q", "-o"]).arg(archive).arg("-d").arg(&tmp);
        } else if let Some(z) = seven_zip() {
            cmd = Command::new(z);
            cmd.args(["x", "-bd", "-y"]).arg(format!("-o{}", tmp.display())).arg(archive);
        } else if ext == ".rar" && has("unrar") {
            cmd = Command::new("unrar");
            cmd.args(["x", "-idq", "-y", "-o+", "--"]).arg(archive).arg(format!("{}/", tmp.display()));
        } else if has("bsdtar") {
            cmd = Command::new("bsdtar");
            cmd.arg("-xf").arg(archive).arg("-C").arg(&tmp);
        } else {
            return Err(missing_tool(ext));
        }
        run_within(cmd, cancel, Some((&tmp, limit)))
    })();
    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(e);
    }
    let items: Vec<PathBuf> = std::fs::read_dir(&tmp).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).collect();
    let made = if items.len() == 1 {
        let only = &items[0];
        let target = free(into, only);
        std::fs::rename(only, &target).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_dir(&tmp);
        target
    } else {
        let target = free(into, &into.join(stem(archive)));
        std::fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
        target
    };
    Ok(made)
}

/// An archive's path from the top (`/`), so a tool never reads one named `-x.zip` as an option.
pub(crate) fn whole_path(archive: &Path) -> PathBuf {
    std::path::absolute(archive).unwrap_or_else(|_| archive.to_path_buf())
}

/// A hidden folder of our own inside `into`, so what is taken out there moves into place
/// without copying.
pub(crate) fn scratch_in(into: &Path) -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0);
    into.join(format!(".rivet-extract-{}-{nanos}", std::process::id()))
}

/// A name that isn't taken in `dir` for what `src` is called: its own, else with a number
/// after it ("Photos 2", "notes 2.txt").
pub fn free_name(dir: &Path, src: &Path) -> PathBuf {
    let name = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
    let taken = |p: &Path| p.exists() || p.symlink_metadata().is_ok();
    let first = dir.join(&name);
    if !taken(&first) {
        return first;
    }
    // The ending stays last, so the file still opens with what it should; an archive's whole
    // ending (".tar.gz") counts as one.
    let (stem, ext) = match archive_ext(&name) {
        Some(e) => name.split_at(name.len() - e.len()),
        None if src.is_dir() => (name.as_str(), ""),
        None => name.rfind('.').filter(|i| *i > 0).map_or((name.as_str(), ""), |i| name.split_at(i)),
    };
    (2..).map(|i| dir.join(format!("{stem} {i}{ext}"))).find(|p| !taken(p)).unwrap_or(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_message() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }

    #[test]
    fn names() {
        assert_eq!(stem(Path::new("/x/photos.tar.gz")), "photos");
        assert_eq!(stem(Path::new("/x/a.b.zip")), "a.b");
        assert!(archive_ext("x.TGZ").is_some());
        assert!(archive_ext("notes.txt").is_none());
        assert!(archive_ext(".zip").is_none());
        assert_eq!(suggest_name(&[PathBuf::from("/x/report.pdf")]), "report");
    }

    /// Compress, list and extract every available format; a folder of loose files comes back
    /// in its own folder, a single folder comes back as itself.
    #[test]
    fn round_trip() {
        let go = AtomicBool::new(false);
        let base = std::env::temp_dir().join(format!("rivet-archive-crate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("src");
        std::fs::create_dir_all(src.join("Folder/inner")).unwrap();
        std::fs::write(src.join("Folder/inner/a.txt"), "hello").unwrap();
        std::fs::write(src.join("Folder/two words.txt"), "spaced").unwrap();
        std::fs::write(src.join("b.txt"), "world").unwrap();
        for f in Format::ALL.into_iter().filter(|f| f.available()) {
            let tag = f.ext().trim_matches('.').replace('.', "-");
            let out = base.join(format!("out-{tag}"));
            std::fs::create_dir_all(&out).unwrap();
            // One folder comes back as itself.
            let arc = out.join(format!("Folder{}", f.ext()));
            compress(&[src.join("Folder")], &arc, f, &go).unwrap_or_else(|e| panic!("{f:?}: {e}"));
            let x = base.join(format!("x-{tag}"));
            std::fs::create_dir_all(&x).unwrap();
            assert_eq!(extract(&arc, &x, &go, &free_name).unwrap(), x.join("Folder"), "{f:?}");
            assert_eq!(std::fs::read_to_string(x.join("Folder/inner/a.txt")).unwrap(), "hello", "{f:?}");
            // A second time, beside the first.
            assert_eq!(extract(&arc, &x, &go, &free_name).unwrap(), x.join("Folder 2"), "{f:?}");
            // What is in it, folders and files, with sizes.
            let l = list(&arc, &go).unwrap_or_else(|e| panic!("{f:?}: {e}"));
            let find = |p: &str| l.iter().find(|e| e.path == p).unwrap_or_else(|| panic!("{f:?}: no {p} in {l:?}"));
            assert!(find("Folder").dir && find("Folder/inner").dir, "{f:?}");
            assert_eq!((find("Folder/inner/a.txt").size, find("Folder/inner/a.txt").dir), (5, false), "{f:?}");
            assert_eq!(find("Folder/two words.txt").size, 6, "{f:?}");
            assert!(find("Folder/inner/a.txt").modified > 1_000_000_000, "{f:?}: {:?}", find("Folder/inner/a.txt"));
            // Only some of it.
            let some = base.join(format!("some-{tag}"));
            std::fs::create_dir_all(&some).unwrap();
            extract_some(&arc, &["Folder/two words.txt".to_string()], &some, &go).unwrap_or_else(|e| panic!("{f:?}: {e}"));
            assert_eq!(std::fs::read_to_string(some.join("Folder/two words.txt")).unwrap(), "spaced", "{f:?}");
            assert!(!some.join("Folder/inner").exists(), "{f:?}");
            // Again, over a file of the same name that was changed: both are kept.
            std::fs::write(some.join("Folder/two words.txt"), "mine").unwrap();
            let made = extract_some(&arc, &["Folder/two words.txt".to_string()], &some, &go).unwrap_or_else(|e| panic!("{f:?}: {e}"));
            assert_eq!(made, [some.join("Folder/two words 2.txt")], "{f:?}");
            assert_eq!(std::fs::read_to_string(some.join("Folder/two words.txt")).unwrap(), "mine", "{f:?}");
            assert_eq!(std::fs::read_to_string(some.join("Folder/two words 2.txt")).unwrap(), "spaced", "{f:?}");
            // A folder picked whose name is taken comes back beside it, whole.
            let made = extract_some(&arc, &["Folder".to_string(), "Folder/inner/a.txt".to_string()], &some, &go).unwrap_or_else(|e| panic!("{f:?}: {e}"));
            assert_eq!(made, [some.join("Folder 2")], "{f:?}");
            assert_eq!(std::fs::read_to_string(some.join("Folder 2/inner/a.txt")).unwrap(), "hello", "{f:?}");
            assert_eq!(std::fs::read_to_string(some.join("Folder/two words.txt")).unwrap(), "mine", "{f:?}");
            assert!(std::fs::read_dir(&some).unwrap().flatten().all(|d| !d.file_name().to_string_lossy().starts_with(".rivet-extract")), "{f:?}");
            // Two items come back in a folder named after the archive.
            let arc2 = out.join(format!("Both{}", f.ext()));
            compress(&[src.join("Folder"), src.join("b.txt")], &arc2, f, &go).unwrap();
            extract(&arc2, &x, &go, &free_name).unwrap();
            assert_eq!(std::fs::read_to_string(x.join("Both/b.txt")).unwrap(), "world", "{f:?}");
            // No temporary folders left behind.
            assert!(std::fs::read_dir(&x).unwrap().flatten().all(|d| !d.file_name().to_string_lossy().starts_with(".rivet-extract")));
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Adding to a zip, a 7z and a plain tar, inside a folder, with a name that is taken.
    #[test]
    fn adding() {
        let go = AtomicBool::new(false);
        let base = std::env::temp_dir().join(format!("rivet-archive-add-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("src/Folder")).unwrap();
        std::fs::create_dir_all(base.join("more/Extra")).unwrap();
        std::fs::write(base.join("src/Folder/a.txt"), "hello").unwrap();
        std::fs::write(base.join("more/a.txt"), "second").unwrap();
        std::fs::write(base.join("more/Extra/c.txt"), "deep").unwrap();
        assert!(!can_add(Path::new("/x/y.tar.gz")));
        for ext in [".zip", ".7z", ".tar"] {
            let arc = base.join(format!("Folder{ext}"));
            if !can_add(&arc) {
                continue;
            }
            match ext {
                ".zip" => compress(&[base.join("src/Folder")], &arc, Format::Zip, &go).unwrap(),
                ".7z" => compress(&[base.join("src/Folder")], &arc, Format::SevenZ, &go).unwrap(),
                _ => run(
                    {
                        let mut c = Command::new("tar");
                        c.args(["-cf"]).arg(&arc).arg("Folder").current_dir(base.join("src"));
                        c
                    },
                    &go,
                )
                .unwrap(),
            }
            let existing: Vec<String> = list(&arc, &go).unwrap().into_iter().map(|e| e.path).collect();
            let added = add(&arc, &[base.join("more/a.txt"), base.join("more/Extra")], "Folder", &existing, &go).unwrap_or_else(|e| panic!("{ext}: {e}"));
            assert_eq!(added, ["Folder/a 2.txt", "Folder/Extra"], "{ext}");
            let l = list(&arc, &go).unwrap();
            let size = |p: &str| l.iter().find(|e| e.path == p).map(|e| e.size).unwrap_or_else(|| panic!("{ext}: no {p} in {l:?}"));
            assert_eq!((size("Folder/a.txt"), size("Folder/a 2.txt"), size("Folder/Extra/c.txt")), (5, 6, 4), "{ext}");
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A RAR (version 4) holding `files` stored as they are, made here since no tool on most
    /// systems writes one.
    fn stored_rar(files: &[(&str, &[u8])]) -> Vec<u8> {
        fn crc32(bytes: &[u8]) -> u32 {
            let mut c = !0u32;
            for b in bytes {
                c ^= *b as u32;
                for _ in 0..8 {
                    c = if c & 1 == 1 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
                }
            }
            !c
        }
        fn block(body: &[u8]) -> Vec<u8> {
            let mut out = ((crc32(body) & 0xFFFF) as u16).to_le_bytes().to_vec();
            out.extend_from_slice(body);
            out
        }
        let mut out = b"Rar!\x1a\x07\x00".to_vec();
        out.extend(block(&[0x73, 0, 0, 13, 0, 0, 0, 0, 0, 0, 0]));
        for (name, data) in files {
            let mut h = vec![0x74];
            h.extend_from_slice(&0x8000u16.to_le_bytes());
            h.extend_from_slice(&((32 + name.len()) as u16).to_le_bytes());
            h.extend_from_slice(&(data.len() as u32).to_le_bytes());
            h.extend_from_slice(&(data.len() as u32).to_le_bytes());
            h.push(0);
            h.extend_from_slice(&crc32(data).to_le_bytes());
            h.extend_from_slice(&((46u32 << 25) | (1 << 21) | (1 << 16)).to_le_bytes());
            h.extend_from_slice(&[20, 0x30]);
            h.extend_from_slice(&(name.len() as u16).to_le_bytes());
            h.extend_from_slice(&0x20u32.to_le_bytes());
            h.extend_from_slice(name.as_bytes());
            out.extend(block(&h));
            out.extend_from_slice(data);
        }
        out.extend_from_slice(&[0xC4, 0x3D, 0x7B, 0x00, 0x40, 0x07, 0x00]);
        out
    }

    /// Comic books are archives by another name: a .cbr is a RAR, read with 7-Zip or unrar, and
    /// a .cb7 a 7z. Without a tool for one, it says which to install.
    #[test]
    fn comic_books() {
        let go = AtomicBool::new(false);
        let base = std::env::temp_dir().join(format!("rivet-archive-comics-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("pages")).unwrap();
        assert_eq!((read_as("Story.CBR"), read_as("Story.cb7"), read_as("Story.cbz"), read_as("cbr")), (Some(".rar"), Some(".7z"), Some(".zip"), None));
        assert_eq!(stem(Path::new("/x/Story.cbr")), "Story");
        assert!(!is_archive_name("Story.cbr"));
        let mut made = Vec::new();
        let cbr = base.join("Story.cbr");
        std::fs::write(&cbr, stored_rar(&[("01.png", b"one"), ("02.png", b"two")])).unwrap();
        made.push((cbr, ".rar"));
        std::fs::write(base.join("pages/01.png"), "one").unwrap();
        std::fs::write(base.join("pages/02.png"), "two").unwrap();
        let cb7 = base.join("Story.cb7");
        let packed = if let Some(z) = seven_zip() {
            run(
                {
                    let mut c = Command::new(z);
                    c.args(["a", "-bd", "-y"]).arg(&cb7).args(["01.png", "02.png"]).current_dir(base.join("pages"));
                    c
                },
                &go,
            )
            .is_ok()
        } else {
            has("bsdtar")
                && run(
                    {
                        let mut c = Command::new("bsdtar");
                        c.args(["--format", "7zip", "-cf"]).arg(&cb7).args(["01.png", "02.png"]).current_dir(base.join("pages"));
                        c
                    },
                    &go,
                )
                .is_ok()
        };
        if packed {
            made.push((cb7, ".7z"));
        }
        for (comic, ext) in made {
            let x = base.join(format!("x{ext}"));
            std::fs::create_dir_all(&x).unwrap();
            let readable = seven_zip().is_some() || has("bsdtar") || (ext == ".rar" && has("unrar"));
            match extract(&comic, &x, &go, &free_name) {
                Ok(dir) => {
                    assert_eq!(dir, x.join("Story"), "{ext}");
                    assert_eq!(std::fs::read_to_string(dir.join("01.png")).unwrap(), "one", "{ext}");
                    assert_eq!(std::fs::read_to_string(dir.join("02.png")).unwrap(), "two", "{ext}");
                }
                Err(e) => assert!(!readable && e == missing_tool(ext), "{ext}: {e}"),
            }
        }
        assert!(missing_tool(".rar").contains("unrar") && missing_tool(".7z").contains("7-Zip"));
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Unpacking one compressed file stops when asked, leaving nothing behind.
    #[test]
    fn stopping_ends_a_single_file() {
        if !has("gzip") {
            return;
        }
        let base = std::env::temp_dir().join(format!("rivet-archive-single-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("x")).unwrap();
        std::fs::write(base.join("notes.txt"), "hello").unwrap();
        assert!(Command::new("gzip").arg(base.join("notes.txt")).status().unwrap().success());
        let arc = base.join("notes.txt.gz");
        assert_eq!(extract(&arc, &base.join("x"), &AtomicBool::new(true), &free_name).err().as_deref(), Some("Cancelled"));
        assert_eq!(std::fs::read_dir(base.join("x")).unwrap().count(), 0);
        let made = extract(&arc, &base.join("x"), &AtomicBool::new(false), &free_name).unwrap();
        assert_eq!((made.clone(), std::fs::read_to_string(&made).unwrap()), (base.join("x/notes.txt"), "hello".to_string()));
        let _ = std::fs::remove_dir_all(&base);
    }

    /// The folder things are laid out in before they are added is this person's alone, and
    /// never one that was already there; a folder that climbs out of the archive is refused.
    #[test]
    fn adding_stages_in_a_folder_of_its_own() {
        use std::os::unix::fs::PermissionsExt;
        let base = std::env::temp_dir().join(format!("rivet-archive-stage-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let one = private_dir(&base, ".rivet-add").unwrap();
        assert_eq!(std::fs::metadata(&one).unwrap().permissions().mode() & 0o777, 0o700);
        // Every name it would try is taken, one by a link to somewhere else: none is used.
        let _ = std::fs::remove_dir_all(&one);
        let elsewhere = base.join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        for _ in 0..4 {
            let made = private_dir(&base, ".rivet-add").unwrap();
            std::fs::remove_dir(&made).unwrap();
            std::os::unix::fs::symlink(&elsewhere, &made).unwrap();
            let next = private_dir(&base, ".rivet-add").unwrap();
            assert!(next != made && next.symlink_metadata().unwrap().file_type().is_dir());
        }
        assert_eq!(std::fs::read_dir(&elsewhere).unwrap().count(), 0);

        let cancel = AtomicBool::new(false);
        std::fs::write(base.join("a.txt"), "a").unwrap();
        assert!(add(&base.join("new.zip"), &[base.join("a.txt")], "../out", &[], &cancel).is_err());
        assert!(add(&base.join("new.zip"), &[base.join("a.txt")], "/tmp", &[], &cancel).is_err());
        assert!(!base.join("new.zip").exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A path that climbs out of the archive (`../name`) is never taken out: it would name
    /// something beside the folder asked for, which stays where it is.
    #[test]
    fn a_path_that_climbs_out_is_left() {
        let go = AtomicBool::new(false);
        let base = std::env::temp_dir().join(format!("rivet-archive-climb-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("into")).unwrap();
        std::fs::write(base.join("into/mine.txt"), "mine").unwrap();
        std::fs::write(base.join("beside.txt"), "beside").unwrap();
        // The archive need not hold it: the paths are refused before any tool runs.
        let arc = base.join("a.tar");
        std::fs::write(&arc, [0u8; 1024]).unwrap();
        for p in ["../mine.txt", "../../beside.txt", "a/../../mine.txt", "/etc/hostname", ".."] {
            assert_eq!(extract_some(&arc, &[p.to_string()], &base.join("into"), &go), Ok(Vec::new()), "{p}");
        }
        assert_eq!(std::fs::read_to_string(base.join("into/mine.txt")).unwrap(), "mine");
        assert_eq!(std::fs::read_to_string(base.join("beside.txt")).unwrap(), "beside");
        assert_eq!(std::fs::read_dir(&base).unwrap().count(), 3);
        let _ = std::fs::remove_dir_all(&base);
    }

    /// An archive that unpacks to more than its limit, in bytes or in files, fails with
    /// [`OVER_LIMIT`] and leaves nothing behind; without a limit it comes out whole.
    #[test]
    fn an_archive_over_its_limit_is_stopped() {
        let go = AtomicBool::new(false);
        let base = std::env::temp_dir().join(format!("rivet-archive-limit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("src/Many")).unwrap();
        // Three megabytes of nothing pack down to a few kilobytes.
        std::fs::write(base.join("src/big.bin"), vec![0u8; 3 << 20]).unwrap();
        for i in 0..40 {
            std::fs::write(base.join(format!("src/Many/{i}.txt")), "x").unwrap();
        }
        let small = Limit { bytes: 1 << 20, files: 1000 };
        let few = Limit { bytes: 1 << 30, files: 10 };
        let empty = |dir: &Path| std::fs::read_dir(dir).unwrap().count() == 0;
        for f in [Format::Zip, Format::TarGz, Format::SevenZ].into_iter().filter(|f| f.available()) {
            let tag = f.ext().trim_matches('.').replace('.', "-");
            let x = base.join(format!("x-{tag}"));
            std::fs::create_dir_all(&x).unwrap();
            let bomb = base.join(format!("big{}", f.ext()));
            compress(&[base.join("src/big.bin")], &bomb, f, &go).unwrap();
            assert!(std::fs::metadata(&bomb).unwrap().len() < 64 * 1024, "{f:?}");
            assert_eq!(extract_within(&bomb, &x, small, &go, &free_name).err().as_deref(), Some(OVER_LIMIT), "{f:?}");
            assert!(empty(&x), "{f:?}");
            let many = base.join(format!("Many{}", f.ext()));
            compress(&[base.join("src/Many")], &many, f, &go).unwrap();
            assert_eq!(extract_within(&many, &x, few, &go, &free_name).err().as_deref(), Some(OVER_LIMIT), "{f:?}");
            assert_eq!(extract_some_within(&many, &["Many".to_string()], &x, few, &go).err().as_deref(), Some(OVER_LIMIT), "{f:?}");
            assert!(empty(&x), "{f:?}");
            // One file of it is within the limit, and the usual limit takes all of it.
            assert_eq!(extract_some_within(&many, &["Many/7.txt".to_string()], &x, few, &go).unwrap(), [x.join("Many/7.txt")], "{f:?}");
            assert_eq!(extract_within(&bomb, &x, Limit::USUAL, &go, &free_name).unwrap(), x.join("big.bin"), "{f:?}");
        }
        if has("gzip") {
            let x = base.join("x-gz");
            std::fs::create_dir_all(&x).unwrap();
            assert!(Command::new("gzip").arg("-k").arg(base.join("src/big.bin")).status().unwrap().success());
            assert_eq!(extract_within(&base.join("src/big.bin.gz"), &x, small, &go, &free_name).err().as_deref(), Some(OVER_LIMIT));
            assert!(empty(&x));
            assert_eq!(std::fs::metadata(extract(&base.join("src/big.bin.gz"), &x, &go, &free_name).unwrap()).unwrap().len(), 3 << 20);
        }
        let (title, line, yes) = past_limit_question("big.zip");
        assert!(title.contains("big.zip") && !line.is_empty() && !yes.is_empty(), "{title} / {line} / {yes}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn stopping_ends_it() {
        let stop = AtomicBool::new(true);
        let dir = std::env::temp_dir();
        assert_eq!(compress(&[dir.join("no-such-file-for-rivet")], &dir.join("rivet-never.zip"), Format::Zip, &stop).err().as_deref().map(|e| e == "Cancelled" || !e.is_empty()), Some(true));
    }
}
