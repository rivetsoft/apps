use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};
use std::time::SystemTime;

/// A file's bytes, read once and shared by everything in the process that asks for the same
/// file while it is unchanged: a font loaded by every egui context, say, is in memory once.
/// Kept only while someone holds it.
pub fn shared_file(path: &Path) -> Option<Arc<Vec<u8>>> {
    type Key = (PathBuf, Option<SystemTime>, u64);
    static FILES: Mutex<Option<HashMap<Key, Weak<Vec<u8>>>>> = Mutex::new(None);
    let meta = std::fs::metadata(path).ok()?;
    let key = (path.to_path_buf(), meta.modified().ok(), meta.len());
    let mut g = FILES.lock().unwrap_or_else(|e| e.into_inner());
    let map = g.get_or_insert_with(HashMap::new);
    if let Some(bytes) = map.get(&key).and_then(Weak::upgrade) {
        return Some(bytes);
    }
    map.retain(|_, w| w.strong_count() > 0);
    let bytes = Arc::new(std::fs::read(path).ok()?);
    map.insert(key, Arc::downgrade(&bytes));
    Some(bytes)
}

/// A read-only file mapped into memory, once per process while held, for a big file a program
/// reads a little of: a CJK font is 20 to 30 MB, and a window draws a few hundred of its glyphs.
/// Its pages come from the page cache and are shared with every process mapping the file; only
/// the pages read count toward this one, and the system can drop them again under pressure.
/// None for a file this user may write: rewritten in place while mapped (a font copied over
/// one in `~/.local/share/fonts`), it would crash the program, so read those with
/// [shared_file]. Packages replace system files with new ones, which leaves a mapping alone.
pub fn mapped_file(path: &Path) -> Option<Arc<memmap2::Mmap>> {
    type Key = (PathBuf, Option<SystemTime>, u64);
    static FILES: Mutex<Option<HashMap<Key, Weak<memmap2::Mmap>>>> = Mutex::new(None);
    if writable(path) {
        return None;
    }
    let meta = std::fs::metadata(path).ok()?;
    let key = (path.to_path_buf(), meta.modified().ok(), meta.len());
    let mut g = FILES.lock().unwrap_or_else(|e| e.into_inner());
    let map = g.get_or_insert_with(HashMap::new);
    if let Some(m) = map.get(&key).and_then(Weak::upgrade) {
        return Some(m);
    }
    map.retain(|_, w| w.strong_count() > 0);
    let file = std::fs::File::open(path).ok()?;
    // SAFETY: the mapping is read only, and font files are replaced, not rewritten in place.
    let m = Arc::new(unsafe { memmap2::Mmap::map(&file) }.ok()?);
    map.insert(key, Arc::downgrade(&m));
    Some(m)
}

/// May this user write the file? Where that can't be asked, yes, so it's read rather than mapped.
fn writable(path: &Path) -> bool {
    #[cfg(any(all(target_os = "linux", target_env = "gnu"), target_os = "freebsd"))]
    {
        use std::os::unix::ffi::OsStrExt;
        let Ok(c) = std::ffi::CString::new(path.as_os_str().as_bytes()) else { return true };
        // SAFETY: a valid C string, and access() only reads it.
        unsafe { libc::access(c.as_ptr(), libc::W_OK) == 0 }
    }
    #[cfg(not(any(all(target_os = "linux", target_env = "gnu"), target_os = "freebsd")))]
    {
        let _ = path;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mapped_file_is_mapped_once_while_held() {
        let p = std::env::temp_dir().join(format!("rivet-mem-mapped-{}", std::process::id()));
        std::fs::write(&p, b"cjk font bytes").unwrap();
        assert!(mapped_file(&p).is_none() || !writable(&p), "a file this user can rewrite isn't mapped");
        let mut ro = std::fs::metadata(&p).unwrap().permissions();
        ro.set_readonly(true);
        std::fs::set_permissions(&p, ro).unwrap();
        if writable(&p) {
            // Running as root, who can write anything.
            std::fs::remove_file(&p).unwrap();
            return;
        }
        let a = mapped_file(&p).unwrap();
        let b = mapped_file(&p).unwrap();
        assert!(Arc::ptr_eq(&a, &b));
        assert_eq!(&a[..], b"cjk font bytes");
        drop((a, b));
        std::fs::remove_file(&p).unwrap();
        assert!(mapped_file(&p).is_none());
    }

    #[test]
    fn the_same_file_is_read_once_while_held() {
        let p = std::env::temp_dir().join(format!("rivet-mem-shared-{}", std::process::id()));
        std::fs::write(&p, b"font bytes").unwrap();
        let a = shared_file(&p).unwrap();
        let b = shared_file(&p).unwrap();
        assert!(Arc::ptr_eq(&a, &b));
        assert_eq!(a.as_slice(), b"font bytes");
        std::fs::write(&p, b"a newer font").unwrap();
        let c = shared_file(&p).unwrap();
        assert_eq!(c.as_slice(), b"a newer font");
        let _ = std::fs::remove_file(&p);
        assert!(shared_file(&p).is_none());
    }
}
