//! The folder collections are kept in, `~/.local/share/rivet-lockbox` for the daemon (the caller
//! says where). The folder is 0700 and every file 0600, owned by the person; a file opened is
//! never followed through a link. Writes take the folder's lock, go to a new file that's synced
//! and renamed over the old one, and keep the previous version as `ID.lockbox.bak`, except a
//! password change (`replace`), which keeps nothing the old password opens.

use crate::{Error, MAX_FILE};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

/// Whether `id` can name a collection file: 1 to 64 of a-z, 0-9 and _, as the Secret Service's
/// object paths allow.
pub fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// The folder of collection files.
#[derive(Debug, Clone)]
pub struct Store {
    dir: PathBuf,
}

/// The folder's lock, held while it's alive.
pub struct Guard {
    _file: File,
}

impl Store {
    /// The folder, made 0700 if it's missing and closed to others if it isn't. Refuses a folder
    /// that's a link or belongs to someone else.
    pub fn open(dir: impl Into<PathBuf>) -> Result<Self, Error> {
        let dir = dir.into();
        match fs::symlink_metadata(&dir) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir)?,
            Err(e) => return Err(e.into()),
        }
        let meta = fs::symlink_metadata(&dir)?;
        if !meta.is_dir() || meta.uid() != euid() {
            return Err(Error::Io(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "the keyring folder isn't a folder of this user's own")));
        }
        if meta.mode() & 0o077 != 0 {
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
        }
        Ok(Self { dir })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn path(&self, id: &str) -> Result<PathBuf, Error> {
        if !valid_id(id) {
            return Err(Error::Format("collection id"));
        }
        Ok(self.dir.join(format!("{id}.lockbox")))
    }

    /// The ids of the collections kept here.
    pub fn ids(&self) -> Result<Vec<String>, Error> {
        let mut ids: Vec<String> = fs::read_dir(&self.dir)?.filter_map(|e| e.ok()?.file_name().into_string().ok()?.strip_suffix(".lockbox").map(str::to_string)).filter(|id| valid_id(id)).collect();
        ids.sort();
        Ok(ids)
    }

    /// Takes the folder's lock, which every write holds, so a password change from PAM and
    /// the daemon's own writes take turns. Read, change and write under one guard.
    pub fn lock(&self) -> Result<Guard, Error> {
        let file = OpenOptions::new().read(true).write(true).create(true).mode(0o600).custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC).open(self.dir.join(".lock"))?;
        // SAFETY: flock on a descriptor this function owns.
        if unsafe { libc::flock(std::os::fd::AsRawFd::as_raw_fd(&file), libc::LOCK_EX) } != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(Guard { _file: file })
    }

    /// A collection file's bytes, or `None` when there's no such collection. Closes a file
    /// left readable by others before reading it.
    pub fn read(&self, id: &str) -> Result<Option<Vec<u8>>, Error> {
        let path = self.path(id)?;
        let mut file = match OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC).open(&path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let meta = file.metadata()?;
        if !meta.is_file() || meta.uid() != euid() {
            return Err(Error::Io(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "a collection file isn't a file of this user's own")));
        }
        if meta.len() > MAX_FILE as u64 {
            return Err(Error::Format("too large"));
        }
        if meta.mode() & 0o077 != 0 {
            file.set_permissions(fs::Permissions::from_mode(0o600))?;
        }
        let mut bytes = Vec::with_capacity(meta.len() as usize);
        Read::by_ref(&mut file).take(MAX_FILE as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() > MAX_FILE {
            return Err(Error::Format("too large"));
        }
        Ok(Some(bytes))
    }

    /// Writes a collection file in place of the old one, whole or not at all; the old one is
    /// kept as the backup. Needs the folder's lock.
    pub fn write(&self, _guard: &Guard, id: &str, bytes: &[u8]) -> Result<(), Error> {
        let path = self.path(id)?;
        let tmp = self.dir.join(format!(".{id}.{}.tmp", std::process::id()));
        let _ = fs::remove_file(&tmp);
        let written = (|| {
            let mut f = OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC).open(&tmp)?;
            f.write_all(bytes)?;
            f.sync_all()
        })();
        if let Err(e) = written {
            let _ = fs::remove_file(&tmp);
            return Err(e.into());
        }
        let backup = self.dir.join(format!("{id}.lockbox.bak"));
        if path.exists() {
            let _ = fs::remove_file(&backup);
            fs::hard_link(&path, &backup)?;
        }
        if let Err(e) = fs::rename(&tmp, &path) {
            let _ = fs::remove_file(&tmp);
            return Err(e.into());
        }
        File::open(&self.dir)?.sync_all()?;
        Ok(())
    }

    /// Writes a collection file in place of the old one and makes the backup the new file too,
    /// so nothing from before is kept: for a password change, after which the old password must
    /// open nothing here. Needs the folder's lock.
    pub fn replace(&self, _guard: &Guard, id: &str, bytes: &[u8]) -> Result<(), Error> {
        let path = self.path(id)?;
        let tmp = self.dir.join(format!(".{id}.{}.tmp", std::process::id()));
        let _ = fs::remove_file(&tmp);
        let written = (|| {
            let mut f = OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC).open(&tmp)?;
            f.write_all(bytes)?;
            f.sync_all()?;
            let backup = self.dir.join(format!("{id}.lockbox.bak"));
            let new_backup = self.dir.join(format!(".{id}.{}.bak.tmp", std::process::id()));
            let _ = fs::remove_file(&new_backup);
            fs::hard_link(&tmp, &new_backup)?;
            if let Err(e) = fs::rename(&new_backup, &backup) {
                let _ = fs::remove_file(&new_backup);
                return Err(e);
            }
            fs::rename(&tmp, &path)
        })();
        if let Err(e) = written {
            let _ = fs::remove_file(&tmp);
            return Err(e.into());
        }
        File::open(&self.dir)?.sync_all()?;
        Ok(())
    }

    /// Deletes a collection file and its backup.
    pub fn remove(&self, _guard: &Guard, id: &str) -> Result<(), Error> {
        let path = self.path(id)?;
        for p in [self.dir.join(format!("{id}.lockbox.bak")), path] {
            match fs::remove_file(&p) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        File::open(&self.dir)?.sync_all()?;
        Ok(())
    }
}

fn euid() -> u32 {
    // SAFETY: geteuid can't fail.
    unsafe { libc::geteuid() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rivet-lockbox-store-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn the_folder_and_files_are_the_persons_alone() {
        let dir = temp("perms");
        let store = Store::open(dir.join("lockbox")).unwrap();
        assert_eq!(fs::metadata(store.dir()).unwrap().mode() & 0o777, 0o700);
        let guard = store.lock().unwrap();
        store.write(&guard, "login", b"first").unwrap();
        let file = store.dir().join("login.lockbox");
        assert_eq!(fs::metadata(&file).unwrap().mode() & 0o777, 0o600);
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(store.read("login").unwrap().unwrap(), b"first");
        assert_eq!(fs::metadata(&file).unwrap().mode() & 0o777, 0o600);
        fs::set_permissions(store.dir(), fs::Permissions::from_mode(0o755)).unwrap();
        drop(guard);
        let store = Store::open(store.dir().to_path_buf()).unwrap();
        assert_eq!(fs::metadata(store.dir()).unwrap().mode() & 0o777, 0o700);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_write_keeps_the_last_version_and_a_removal_takes_both() {
        let dir = temp("write");
        let store = Store::open(&dir).unwrap();
        let guard = store.lock().unwrap();
        assert_eq!(store.read("login").unwrap(), None);
        store.write(&guard, "login", b"one").unwrap();
        store.write(&guard, "login", b"two").unwrap();
        assert_eq!(store.read("login").unwrap().unwrap(), b"two");
        assert_eq!(fs::read(dir.join("login.lockbox.bak")).unwrap(), b"one");
        assert_eq!(fs::metadata(dir.join("login.lockbox.bak")).unwrap().mode() & 0o777, 0o600);
        assert_eq!(store.ids().unwrap(), vec!["login".to_string()]);
        store.remove(&guard, "login").unwrap();
        assert!(store.ids().unwrap().is_empty());
        assert!(!dir.join("login.lockbox.bak").exists());
        assert!(fs::read_dir(&dir).unwrap().all(|e| e.unwrap().file_name() == ".lock"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_replacement_keeps_nothing_from_before() {
        let dir = temp("replace");
        let store = Store::open(&dir).unwrap();
        let guard = store.lock().unwrap();
        store.write(&guard, "login", b"one").unwrap();
        store.write(&guard, "login", b"two").unwrap();
        store.replace(&guard, "login", b"three").unwrap();
        assert_eq!(store.read("login").unwrap().unwrap(), b"three");
        assert_eq!(fs::read(dir.join("login.lockbox.bak")).unwrap(), b"three");
        assert_eq!(fs::metadata(dir.join("login.lockbox.bak")).unwrap().mode() & 0o777, 0o600);
        let names: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).filter(|n| n != ".lock").collect();
        assert_eq!(names.len(), 2, "{names:?}");
        store.write(&guard, "login", b"four").unwrap();
        assert_eq!(fs::read(dir.join("login.lockbox.bak")).unwrap(), b"three");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn links_and_odd_names_are_refused() {
        let dir = temp("links");
        let store = Store::open(&dir).unwrap();
        fs::write(dir.join("elsewhere"), b"not a keyring").unwrap();
        std::os::unix::fs::symlink(dir.join("elsewhere"), dir.join("login.lockbox")).unwrap();
        assert!(store.read("login").is_err());
        assert!(store.read("../login").is_err());
        assert!(store.read("Login").is_err());
        assert!(!valid_id("") && !valid_id(&"a".repeat(65)) && valid_id("login") && valid_id("my_passwords_2"));
        let link = temp("dirlink");
        std::os::unix::fs::symlink(&dir, &link).unwrap();
        assert!(Store::open(&link).is_err());
        fs::remove_file(link).unwrap();
        fs::remove_dir_all(dir).unwrap();
    }
}
