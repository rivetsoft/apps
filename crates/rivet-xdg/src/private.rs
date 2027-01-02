//! Files only this person can open, in the shared temporary folder: a folder of its own, made
//! fresh each time (0700, created where nothing was, so nothing already there is followed), with
//! the files written into it made 0600. For the person's data that has to be a file for a moment,
//! such as a request body handed to curl or a picture another program writes out.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// A private folder in the temporary folder, taken away with what's in it when dropped.
#[derive(Debug)]
pub struct Dir {
    path: PathBuf,
}

impl Dir {
    /// A new, empty folder named after `tag` (`rivet-recap`) in the temporary folder.
    pub fn new(tag: &str) -> io::Result<Dir> {
        Dir::new_in(&std::env::temp_dir(), tag)
    }

    /// A new, empty folder named after `tag` in `base`.
    pub fn new_in(base: &Path, tag: &str) -> io::Result<Dir> {
        let mut last = None;
        for _ in 0..16 {
            let path = base.join(format!("{tag}-{:016x}", random()));
            match std::fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Ok(Dir { path }),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => last = Some(e),
                Err(e) => return Err(e),
            }
        }
        Err(last.unwrap_or_else(|| io::Error::other("no free name")))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Write a new file called `name` in the folder, readable only by this person. A file already
    /// there isn't written over.
    pub fn write(&self, name: &str, bytes: impl AsRef<[u8]>) -> io::Result<PathBuf> {
        let path = self.path.join(name);
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path)?;
        f.write_all(bytes.as_ref())?;
        Ok(path)
    }

    /// Keep the folder after all, for files that must outlive this value (a copy another app has
    /// open); the caller takes it away.
    pub fn keep(mut self) -> PathBuf {
        std::mem::take(&mut self.path)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        if !self.path.as_os_str().is_empty() {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }
}

/// A name part no one can guess ahead: the standard library's random hash keys, stirred with the
/// time and a count.
fn random() -> u64 {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let mut h = RandomState::new().build_hasher();
    h.write_u64(COUNT.fetch_add(1, Ordering::Relaxed));
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    h.write_u32(std::process::id());
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn mode(p: &Path) -> u32 {
        std::fs::symlink_metadata(p).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn a_folder_is_private_fresh_and_gone_when_dropped() {
        let a = Dir::new("rivet-xdg-private-test").unwrap();
        let b = Dir::new("rivet-xdg-private-test").unwrap();
        assert_ne!(a.path(), b.path());
        assert_eq!(mode(a.path()), 0o700);
        let file = a.write("body.json", "{}").unwrap();
        assert_eq!(mode(&file), 0o600);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "{}");
        assert!(a.write("body.json", "again").is_err(), "a file already there isn't written over");
        let path = a.path().to_path_buf();
        drop(a);
        assert!(!path.exists());
        let kept = b.keep();
        assert!(kept.is_dir());
        std::fs::remove_dir_all(kept).unwrap();
    }
}
