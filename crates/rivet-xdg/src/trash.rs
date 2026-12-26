//! The desktop's trash (`~/.local/share/Trash`), as the freedesktop trash spec has it, so
//! other file managers can see and restore what is thrown away here, and the other way round.

use std::path::{Path, PathBuf};

use crate::places::{self, percent_encode_path, split_name, trash_dir};

/// Move `src` to the trash, with the note saying where it came from and when. `mv` does the
/// moving (an app with its own, that shows progress, passes it); the note is taken back if it
/// fails. Returns where it now is in the trash.
pub fn trash_with(src: &Path, mv: impl FnOnce(&Path, &Path) -> std::io::Result<()>) -> std::io::Result<PathBuf> {
    let tdir = trash_dir();
    let files = tdir.join("files");
    let info = tdir.join("info");
    std::fs::create_dir_all(&files)?;
    std::fs::create_dir_all(&info)?;
    let name = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
    let (stem, ext) = split_name(&name, src.is_dir());
    let mut tname = name.clone();
    let mut i = 2;
    while files.join(&tname).symlink_metadata().is_ok() || info.join(format!("{tname}.trashinfo")).exists() {
        tname = format!("{stem}.{i}{ext}");
        i += 1;
    }
    let parent = src.parent().unwrap_or(Path::new("/"));
    let abs = std::fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf()).join(&name);
    let content = format!("[Trash Info]\nPath={}\nDeletionDate={}\n", percent_encode_path(&abs), local_now());
    let info_path = info.join(format!("{tname}.trashinfo"));
    std::fs::write(&info_path, content)?;
    let trashed = files.join(&tname);
    if let Err(e) = mv(src, &trashed) {
        let _ = std::fs::remove_file(&info_path);
        return Err(e);
    }
    Ok(trashed)
}

/// Move `src` to the trash: renamed into it, or copied and then removed when it is on another
/// drive.
pub fn trash(src: &Path) -> std::io::Result<PathBuf> {
    trash_with(src, |from, to| match std::fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(e) if e.raw_os_error() == Some(libc::EXDEV) => {
            copy_all(from, to)?;
            remove_all(from)
        }
        Err(e) => Err(e),
    })
}

/// Delete everything in the trash, for good. What can't be deleted stays with its note, so it
/// can still be put back, and is named in the error, one item to a line with why.
pub fn empty() -> std::io::Result<()> {
    empty_in(&trash_dir())
}

fn empty_in(trash: &Path) -> std::io::Result<()> {
    let mut left: Vec<std::ffi::OsString> = Vec::new();
    let mut why: Vec<String> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(trash.join("files")) {
        for e in rd.flatten() {
            if let Err(err) = remove_all(&e.path()) {
                why.push(format!("{}: {err}", e.file_name().to_string_lossy()));
                left.push(e.file_name());
            }
        }
    }
    if let Ok(rd) = std::fs::read_dir(trash.join("info")) {
        for e in rd.flatten() {
            let note = e.path();
            let kept = note.extension().is_some_and(|x| x == "trashinfo") && note.file_stem().is_some_and(|item| left.iter().any(|l| l == item));
            if !kept {
                let _ = remove_all(&note);
            }
        }
    }
    if why.is_empty() { Ok(()) } else { Err(std::io::Error::other(why.join("\n"))) }
}

/// Whether anything is in the trash.
pub fn is_empty() -> bool {
    places::trash_is_empty()
}

fn remove_all(p: &Path) -> std::io::Result<()> {
    if !std::fs::symlink_metadata(p)?.is_dir() {
        return std::fs::remove_file(p);
    }
    match std::fs::remove_dir_all(p) {
        // A folder its owner may not write to (a package cache, a copy from a CD) can't have
        // what's in it removed. It is being thrown away: let the owner write, and go again.
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            unlock(p);
            std::fs::remove_dir_all(p)
        }
        done => done,
    }
}

/// Let the owner read, write and open every folder from `dir` down. Links are not followed.
fn unlock(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let Ok(meta) = std::fs::symlink_metadata(dir) else { return };
    if !meta.is_dir() {
        return;
    }
    let mode = meta.permissions().mode();
    if mode & 0o700 != 0o700 {
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(mode | 0o700));
    }
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            unlock(&e.path());
        }
    }
}

fn copy_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(src)?;
    if meta.file_type().is_symlink() {
        std::os::unix::fs::symlink(std::fs::read_link(src)?, dst)
    } else if meta.is_dir() {
        std::fs::create_dir(dst)?;
        for e in std::fs::read_dir(src)? {
            let e = e?;
            copy_all(&e.path(), &dst.join(e.file_name()))?;
        }
        Ok(())
    } else {
        std::fs::copy(src, dst).map(|_| ())
    }
}

/// The local time now as the spec writes it: `2026-11-23T21:43:05`.
fn local_now() -> String {
    // SAFETY: localtime_r only writes into the tm it is given.
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec)
    }
}

#[cfg(test)]
mod tests {
    /// Emptying gets past folders that can't be written to, and what still can't go keeps its
    /// note and is named.
    #[test]
    fn emptying_removes_locked_folders_and_keeps_the_notes_of_what_stays() {
        use std::os::unix::fs::PermissionsExt;
        let trash = std::env::temp_dir().join(format!("rivet-xdg-empty-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&trash);
        let (files, info) = (trash.join("files"), trash.join("info"));
        std::fs::create_dir_all(files.join("cache/pkg")).unwrap();
        std::fs::create_dir_all(&info).unwrap();
        std::fs::write(files.join("cache/pkg/lib.rs"), "x").unwrap();
        std::fs::write(files.join("note.txt"), "x").unwrap();
        for n in ["cache", "note.txt", "gone"] {
            std::fs::write(info.join(format!("{n}.trashinfo")), "[Trash Info]\n").unwrap();
        }
        for locked in ["cache/pkg", "cache"] {
            std::fs::set_permissions(files.join(locked), std::fs::Permissions::from_mode(0o555)).unwrap();
        }
        super::empty_in(&trash).unwrap();
        assert_eq!(std::fs::read_dir(&files).unwrap().count(), 0);
        assert_eq!(std::fs::read_dir(&info).unwrap().count(), 0);

        // An item that can't be removed (the Trash itself can't be written to) is named, and
        // keeps its note; a note with no item goes.
        std::fs::write(files.join("stuck.txt"), "x").unwrap();
        std::fs::write(info.join("stuck.txt.trashinfo"), "[Trash Info]\n").unwrap();
        std::fs::write(info.join("other.trashinfo"), "[Trash Info]\n").unwrap();
        std::fs::set_permissions(&files, std::fs::Permissions::from_mode(0o555)).unwrap();
        let emptied = super::empty_in(&trash);
        std::fs::set_permissions(&files, std::fs::Permissions::from_mode(0o755)).unwrap();
        match emptied {
            Err(e) => {
                assert!(e.to_string().starts_with("stuck.txt: "), "{e}");
                assert!(files.join("stuck.txt").exists() && info.join("stuck.txt.trashinfo").exists());
            }
            // The administrator may delete it all the same.
            Ok(()) => assert!(!files.join("stuck.txt").exists() && !info.join("stuck.txt.trashinfo").exists()),
        }
        assert!(!info.join("other.trashinfo").exists());
        std::fs::remove_dir_all(&trash).unwrap();
    }

    #[test]
    fn the_time_reads_as_the_spec_writes_it() {
        let t = super::local_now();
        assert_eq!(t.len(), 19);
        assert_eq!(&t[10..11], "T");
    }
}
