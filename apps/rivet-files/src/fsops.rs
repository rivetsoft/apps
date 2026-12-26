//! File operations: copy, move, trash (freedesktop trash spec), restore, delete.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::places;
use rivet_i18n::t;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OpKind {
    Copy,
    Move,
    Trash,
    Delete,
    Restore,
    EmptyTrash,
    Compress,
    Extract,
    Convert,
    Resize,
}

impl OpKind {
    pub fn verb(&self) -> &'static str {
        match self {
            OpKind::Copy => t!("op-copy"),
            OpKind::Move => t!("op-move"),
            OpKind::Trash => t!("op-trash"),
            OpKind::Delete => t!("op-delete"),
            OpKind::Restore => t!("op-restore"),
            OpKind::EmptyTrash => t!("op-emptytrash"),
            OpKind::Compress => t!("op-compress"),
            OpKind::Extract => t!("op-extract"),
            OpKind::Convert => t!("op-convert"),
            OpKind::Resize => t!("op-resize"),
        }
    }
}

/// Shared progress of a background operation.
pub struct Progress {
    pub kind: OpKind,
    pub total_items: usize,
    pub done_items: AtomicU64,
    pub bytes_done: AtomicU64,
    pub current: Mutex<String>,
    pub finished: AtomicBool,
    pub cancel: AtomicBool,
    pub errors: Mutex<Vec<String>>,
    pub created: Mutex<Vec<PathBuf>>,
    /// Archives left alone because they unpack to more than the limit, and where they were
    /// going: the person is asked about each.
    pub over_limit: Mutex<Vec<(PathBuf, PathBuf)>>,
    /// (source, result) for every item that succeeded — what undo needs.
    pub done: Mutex<Vec<(PathBuf, PathBuf)>>,
    /// Why this operation runs: 0 = you did it, 1 = an undo, 2 = a redo.
    pub role: u8,
}

impl Progress {
    pub(crate) fn blank(kind: OpKind, total: usize, role: u8) -> Progress {
        Progress {
            kind,
            total_items: total.max(1),
            done_items: AtomicU64::new(0),
            bytes_done: AtomicU64::new(0),
            current: Mutex::new(String::new()),
            finished: AtomicBool::new(false),
            cancel: AtomicBool::new(false),
            errors: Mutex::new(Vec::new()),
            created: Mutex::new(Vec::new()),
            over_limit: Mutex::new(Vec::new()),
            done: Mutex::new(Vec::new()),
            role,
        }
    }
}

pub fn spawn_op(kind: OpKind, sources: Vec<PathBuf>, dest: Option<PathBuf>) -> Arc<Progress> {
    spawn_op_role(kind, sources, dest, 0)
}

/// Move each item to an exact path (used to undo a move). Recorded as a Move.
pub fn spawn_move_pairs(pairs: Vec<(PathBuf, PathBuf)>, role: u8) -> Arc<Progress> {
    let p = Arc::new(Progress::blank(OpKind::Move, pairs.len(), role));
    let pp = p.clone();
    std::thread::spawn(move || {
        for (src, dst) in pairs {
            if pp.cancel.load(Ordering::Relaxed) {
                break;
            }
            *pp.current.lock().unwrap_or_else(|e| e.into_inner()) = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let target = if dst.symlink_metadata().is_ok() { unique_target(dst.parent().unwrap_or(Path::new("/")), &dst) } else { dst };
            if let Some(parent) = target.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            match move_path(&src, &target, &pp) {
                Ok(()) => {
                    pp.created.lock().unwrap_or_else(|e| e.into_inner()).push(target.clone());
                    pp.done.lock().unwrap_or_else(|e| e.into_inner()).push((src, target));
                }
                // Stopped by Cancel: that isn't something that went wrong.
                Err(_) if pp.cancel.load(Ordering::Relaxed) => {}
                Err(e) => pp.errors.lock().unwrap_or_else(|e| e.into_inner()).push(format!("{}: {e}", src.display())),
            }
            pp.done_items.fetch_add(1, Ordering::Relaxed);
        }
        pp.finished.store(true, Ordering::Release);
    });
    p
}

pub fn spawn_op_role(kind: OpKind, sources: Vec<PathBuf>, dest: Option<PathBuf>, role: u8) -> Arc<Progress> {
    let p = Arc::new(Progress::blank(kind, sources.len(), role));
    let pp = p.clone();
    std::thread::spawn(move || {
        if kind == OpKind::EmptyTrash
            && let Err(e) = empty_trash() {
                pp.errors.lock().unwrap_or_else(|e| e.into_inner()).push(e.to_string());
            }
        for src in sources {
            if pp.cancel.load(Ordering::Relaxed) {
                break;
            }
            *pp.current.lock().unwrap_or_else(|e| e.into_inner()) = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let res: std::io::Result<Option<PathBuf>> = match kind {
                OpKind::Copy => {
                    let d = dest.as_ref().unwrap();
                    if into_itself(&src, d) {
                        Err(std::io::Error::other(t!("op-error-copy-into-itself")))
                    } else {
                        let target = unique_target(d, &src);
                        copy_whole(&src, &target, &pp).map(|_| Some(target))
                    }
                }
                OpKind::Move => {
                    let d = dest.as_ref().unwrap();
                    if src.parent() == Some(d.as_path()) {
                        Ok(None)
                    } else if into_itself(&src, d) {
                        Err(std::io::Error::other(t!("op-error-move-into-itself")))
                    } else {
                        let target = unique_target(d, &src);
                        move_path(&src, &target, &pp).map(|_| Some(target))
                    }
                }
                OpKind::Trash => trash(&src).map(Some),
                OpKind::Delete => remove_recursive(&src).map(|_| {
                    forget_trashed(&src);
                    None
                }),
                OpKind::Restore => restore_from_trash(&src).map(Some),
                // These run through archive::spawn_compress / spawn_extract.
                OpKind::EmptyTrash | OpKind::Compress | OpKind::Extract | OpKind::Convert | OpKind::Resize => Ok(None),
            };
            match res {
                Ok(Some(c)) => {
                    pp.done.lock().unwrap_or_else(|e| e.into_inner()).push((src.clone(), c.clone()));
                    // Trashed items aren't "created" in the folder you're looking at.
                    if kind != OpKind::Trash {
                        pp.created.lock().unwrap_or_else(|e| e.into_inner()).push(c);
                    }
                }
                Ok(None) => {}
                // Stopped by Cancel: that isn't something that went wrong.
                Err(_) if pp.cancel.load(Ordering::Relaxed) => {}
                Err(e) => pp.errors.lock().unwrap_or_else(|e| e.into_inner()).push(format!(
                    "{}: {}",
                    src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                    e
                )),
            }
            pp.done_items.fetch_add(1, Ordering::Relaxed);
        }
        pp.finished.store(true, Ordering::Release);
    });
    p
}

/// Whether `dest` is the folder `src` or inside it, through symlinks too, so copying or moving `src` there would never end.
fn into_itself(src: &Path, dest: &Path) -> bool {
    if !std::fs::symlink_metadata(src).is_ok_and(|m| m.is_dir()) {
        return false;
    }
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    dest.starts_with(src) || real(dest).starts_with(real(src))
}

/// "photo.jpg" -> "photo (copy).jpg", "photo (copy 2).jpg", ... if the name is taken.
pub fn unique_target(dir: &Path, src: &Path) -> PathBuf {
    let name = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
    let candidate = dir.join(&name);
    if !candidate.exists() && candidate.symlink_metadata().is_err() {
        return candidate;
    }
    let is_dir = src.is_dir();
    let (stem, ext) = split_name(&name, is_dir);
    for i in 1.. {
        let suffix = if i == 1 { t!("copy-suffix").to_string() } else { t!("copy-suffix-n", n = i.to_string()) };
        let c = dir.join(format!("{stem}{suffix}{ext}"));
        if !c.exists() && c.symlink_metadata().is_err() {
            return c;
        }
    }
    unreachable!()
}

pub fn unique_new_name(dir: &Path, base: &str) -> PathBuf {
    let c = dir.join(base);
    if !c.exists() {
        return c;
    }
    let (stem, ext) = split_name(base, false);
    for i in 2.. {
        let c = dir.join(format!("{stem} {i}{ext}"));
        if !c.exists() {
            return c;
        }
    }
    unreachable!()
}

/// Split "archive.tar.gz" into ("archive", ".tar.gz"); folders have no extension.
pub use rivet_xdg::places::split_name;

/// Give `dst` the modified time `meta` has, a link's own included: a copy of a photo is as old
/// as the photo, and a folder moved to another drive still sorts by date. A folder gets its time
/// once everything is in it, since each file put there changes it. Where the time can't be set
/// (some network shares), the copy keeps the time it was made.
fn keep_modified(dst: &Path, meta: &std::fs::Metadata) {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::MetadataExt;
    let Ok(path) = std::ffi::CString::new(dst.as_os_str().as_bytes()) else { return };
    // SAFETY: an all-zero timespec is a valid one.
    let mut times: [libc::timespec; 2] = unsafe { std::mem::zeroed() };
    // The time it was last opened is left as it is: it has just been made.
    times[0].tv_nsec = libc::UTIME_OMIT;
    times[1].tv_sec = meta.mtime() as _;
    times[1].tv_nsec = meta.mtime_nsec() as _;
    // SAFETY: utimensat(2) with a path that ends in a zero byte and two timespecs.
    unsafe { libc::utimensat(libc::AT_FDCWD, path.as_ptr(), times.as_ptr(), libc::AT_SYMLINK_NOFOLLOW) };
}

pub(crate) fn copy_recursive(src: &Path, dst: &Path, p: &Progress) -> std::io::Result<()> {
    if p.cancel.load(Ordering::Relaxed) {
        return Err(std::io::Error::other(t!("op-error-cancelled")));
    }
    let meta = std::fs::symlink_metadata(src)?;
    if meta.file_type().is_symlink() {
        let target = std::fs::read_link(src)?;
        std::os::unix::fs::symlink(target, dst)?;
    } else if meta.is_dir() {
        std::fs::create_dir(dst)?;
        for e in std::fs::read_dir(src)? {
            let e = e?;
            copy_recursive(&e.path(), &dst.join(e.file_name()), p)?;
        }
        let _ = std::fs::set_permissions(dst, meta.permissions());
    } else {
        // A file that stopped partway (a full disk, a drive pulled out) is taken away again:
        // under its own name it would pass for the whole file.
        let n = std::fs::copy(src, dst).inspect_err(|_| {
            let _ = std::fs::remove_file(dst);
        })?;
        p.bytes_done.fetch_add(n, Ordering::Relaxed);
    }
    keep_modified(dst, &meta);
    Ok(())
}

/// Copy `src` to `dst`, which isn't there yet. Stopped by Cancel, what was made of it so far
/// is taken away again: half a folder under the folder's own name would pass for all of it.
pub(crate) fn copy_whole(src: &Path, dst: &Path, p: &Progress) -> std::io::Result<()> {
    copy_recursive(src, dst, p).inspect_err(|_| {
        if p.cancel.load(Ordering::Relaxed) {
            let _ = remove_recursive(dst);
        }
    })
}

pub(crate) fn move_path(src: &Path, dst: &Path, p: &Progress) -> std::io::Result<()> {
    match std::fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(e) if e.raw_os_error() == Some(libc::EXDEV) => {
            copy_whole(src, dst, p)?;
            remove_recursive(src)
        }
        Err(e) => Err(e),
    }
}

pub fn remove_recursive(p: &Path) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(p)?;
    if meta.is_dir() {
        std::fs::remove_dir_all(p)
    } else {
        std::fs::remove_file(p)
    }
}

/// Move to ~/.local/share/Trash following the freedesktop trash spec so the
/// desktop's own trash (and other file managers) can see and restore it.
pub fn trash(src: &Path) -> std::io::Result<PathBuf> {
    rivet_xdg::trash::trash_with(src, |from, to| move_path(from, to, &Progress::blank(OpKind::Trash, 1, 0)))
}

/// Whether `p` is one of the items in the Trash (not something inside a trashed folder).
pub fn in_trash(p: &Path) -> bool {
    p.parent() == Some(places::trash_dir().join("files").as_path())
}

/// An item deleted from the Trash for good takes its note with it: the note would stay behind
/// naming nothing, and the next item trashed under that name would be given another.
fn forget_trashed(deleted: &Path) {
    if in_trash(deleted)
        && let Some(name) = deleted.file_name()
    {
        let mut note = name.to_os_string();
        note.push(".trashinfo");
        let _ = std::fs::remove_file(places::trash_dir().join("info").join(note));
    }
}

/// Where a trashed item originally lived, and when it was deleted.
pub fn trash_info(trashed: &Path) -> Option<(PathBuf, String)> {
    let name = trashed.file_name()?.to_string_lossy().to_string();
    let info = places::trash_dir().join("info").join(format!("{name}.trashinfo"));
    let text = std::fs::read_to_string(info).ok()?;
    let mut path = None;
    let mut date = String::new();
    for line in text.lines() {
        if let Some(p) = line.strip_prefix("Path=") {
            path = Some(PathBuf::from(places::percent_decode(p)));
        }
        if let Some(d) = line.strip_prefix("DeletionDate=") {
            date = d.replace('T', " ");
        }
    }
    path.map(|p| (p, date))
}

pub fn restore_from_trash(trashed: &Path) -> std::io::Result<PathBuf> {
    let (orig, _) = trash_info(trashed).ok_or_else(|| std::io::Error::other(t!("op-error-no-restore-info")))?;
    let parent = orig.parent().unwrap_or(Path::new("/")).to_path_buf();
    std::fs::create_dir_all(&parent)?;
    let target = if orig.exists() { unique_target(&parent, &orig) } else { orig };
    let dummy = Progress::blank(OpKind::Restore, 1, 0);
    move_path(trashed, &target, &dummy)?;
    let name = trashed.file_name().unwrap().to_string_lossy().to_string();
    let _ = std::fs::remove_file(places::trash_dir().join("info").join(format!("{name}.trashinfo")));
    Ok(target)
}

pub fn empty_trash() -> std::io::Result<()> {
    rivet_xdg::trash::empty()
}

/// Total size and number of files below a folder (stops after a time limit).
pub fn dir_size(p: &Path, deadline: std::time::Instant) -> (u64, u64, bool) {
    let mut size = 0;
    let mut count = 0;
    let mut stack = vec![p.to_path_buf()];
    while let Some(d) = stack.pop() {
        if std::time::Instant::now() > deadline {
            return (size, count, false);
        }
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                if let Ok(m) = e.metadata() {
                    count += 1;
                    if m.is_dir() && !e.file_type().map(|t| t.is_symlink()).unwrap_or(false) {
                        stack.push(e.path());
                    } else {
                        size += m.len();
                    }
                }
            }
        }
    }
    (size, count, true)
}

pub use rivet_xdg::text::human_size;

#[cfg(test)]
mod tests {
    use super::*;

    fn wait(p: &Arc<Progress>) {
        while !p.finished.load(Ordering::Acquire) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// A copy is as old as what it was copied from: files, the folders around them and links.
    #[test]
    fn copies_keep_their_modified_times() {
        use std::time::{Duration, SystemTime};
        let root = std::env::temp_dir().join(format!("rivet-dates-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (album, to) = (root.join("Album"), root.join("to"));
        std::fs::create_dir_all(album.join("2019")).unwrap();
        std::fs::create_dir_all(&to).unwrap();
        std::fs::write(album.join("2019/beach.jpg"), "sand").unwrap();
        std::os::unix::fs::symlink("2019/beach.jpg", album.join("favorite")).unwrap();
        // Oldest last: setting a file's time doesn't change its folder's, and nothing is added after.
        let day = |n: u64| SystemTime::UNIX_EPOCH + Duration::from_secs(1_500_000_000 + n * 86_400);
        let set = |p: &Path, t: SystemTime| std::fs::File::open(p).unwrap().set_modified(t).unwrap();
        set(&album.join("2019/beach.jpg"), day(1));
        set(&album.join("2019"), day(2));
        set(&album, day(3));
        let modified = |p: &Path| std::fs::symlink_metadata(p).unwrap().modified().unwrap();
        let link_made = modified(&album.join("favorite"));

        let p = spawn_op(OpKind::Copy, vec![album.clone()], Some(to.clone()));
        wait(&p);
        assert_eq!(*p.errors.lock().unwrap(), Vec::<String>::new());
        assert_eq!(modified(&to.join("Album/2019/beach.jpg")), day(1));
        assert_eq!(modified(&to.join("Album/2019")), day(2));
        assert_eq!(modified(&to.join("Album")), day(3));
        assert_eq!(modified(&to.join("Album/favorite")), link_made);
        assert_eq!(std::fs::read_to_string(to.join("Album/favorite")).unwrap(), "sand");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn names_and_copies() {
        assert_eq!(split_name("photo.jpg", false), ("photo".into(), ".jpg".into()));
        assert_eq!(split_name("a.tar.gz", false), ("a".into(), ".tar.gz".into()));
        assert_eq!(split_name(".bashrc", false), (".bashrc".into(), "".into()));
        assert_eq!(split_name("dir.d", true), ("dir.d".into(), "".into()));

        let root = std::env::temp_dir().join(format!("rivet-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let a = root.join("a");
        let b = root.join("b");
        std::fs::create_dir_all(a.join("sub")).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(a.join("note.txt"), "hello").unwrap();
        std::fs::write(a.join("sub/deep.txt"), "deep").unwrap();

        // copy a file into its own folder -> "(copy)"
        let p = spawn_op(OpKind::Copy, vec![a.join("note.txt")], Some(a.clone()));
        wait(&p);
        assert!(a.join("note (copy).txt").exists());
        // copy a folder recursively
        let p = spawn_op(OpKind::Copy, vec![a.join("sub")], Some(b.clone()));
        wait(&p);
        assert_eq!(std::fs::read_to_string(b.join("sub/deep.txt")).unwrap(), "deep");
        // move a file
        let p = spawn_op(OpKind::Move, vec![a.join("note.txt")], Some(b.clone()));
        wait(&p);
        assert!(!a.join("note.txt").exists() && b.join("note.txt").exists());
        // moving a folder into itself is refused
        let p = spawn_op(OpKind::Move, vec![b.clone()], Some(b.join("sub")));
        wait(&p);
        assert_eq!(p.errors.lock().unwrap_or_else(|e| e.into_inner()).len(), 1);
        // copying a folder into itself or its subfolder is refused, through a symlink too
        std::os::unix::fs::symlink(b.join("sub"), root.join("link")).unwrap();
        for dest in [b.clone(), b.join("sub"), root.join("link")] {
            let p = spawn_op(OpKind::Copy, vec![b.clone()], Some(dest));
            wait(&p);
            assert_eq!(p.errors.lock().unwrap_or_else(|e| e.into_inner()).len(), 1);
        }
        assert!(!b.join("b").exists() && !b.join("sub/b").exists());
        // delete
        let p = spawn_op(OpKind::Delete, vec![b.join("sub")], None);
        wait(&p);
        assert!(!b.join("sub").exists());
        assert_eq!(unique_new_name(&a, "Untitled Folder"), a.join("Untitled Folder"));
        std::fs::create_dir(a.join("Untitled Folder")).unwrap();
        assert_eq!(unique_new_name(&a, "Untitled Folder"), a.join("Untitled Folder 2"));
        assert_eq!(human_size(1500), "1.5 kB");
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// Cancel partway through a folder: nothing is reported as having gone wrong, and the copy is
    /// either all there or not there at all.
    #[test]
    fn a_cancelled_copy_leaves_no_half_made_folder() {
        let root = std::env::temp_dir().join(format!("rivet-cancel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (from, to) = (root.join("from/Photos"), root.join("to"));
        std::fs::create_dir_all(&from).unwrap();
        std::fs::create_dir_all(&to).unwrap();
        for i in 0..2000 {
            std::fs::write(from.join(format!("{i}.txt")), "picture").unwrap();
        }
        let p = spawn_op(OpKind::Copy, vec![from.clone()], Some(to.clone()));
        while p.bytes_done.load(Ordering::Relaxed) == 0 && !p.finished.load(Ordering::Acquire) {
            std::thread::yield_now();
        }
        p.cancel.store(true, Ordering::Relaxed);
        wait(&p);
        assert_eq!(*p.errors.lock().unwrap(), Vec::<String>::new());
        let copied = std::fs::read_dir(to.join("Photos")).map(|d| d.count()).unwrap_or(0);
        assert!(copied == 0 || copied == 2000, "{copied} of 2000 files left behind");
        assert_eq!(copied == 2000, p.done.lock().unwrap().len() == 1);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
