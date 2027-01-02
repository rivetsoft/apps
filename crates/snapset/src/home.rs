use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

/// One home at a time: the environment belongs to the whole process.
static LOCK: Mutex<()> = Mutex::new(());

const VARS: [&str; 7] = ["HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME", "XDG_STATE_HOME", "XDG_RUNTIME_DIR", "TMPDIR"];

/// A throwaway home folder for a test, as a fresh account would have: `HOME` and the XDG base
/// folders point into a new temporary folder while it lives, and are put back, with the folder
/// removed, when it's dropped (even when the test fails). `SNAPSET_KEEP=1` keeps the folder.
///
/// Changing the environment is process-wide, so homes take turns behind one lock: two tests in
/// one process that each hold a `Home` run one after the other. Code that reads the environment
/// on other threads of its own while a home is set up or put back can race with it; keep such
/// tests in a test binary of their own, or run them under `cargo nextest`.
pub struct Home {
    root: PathBuf,
    saved: Vec<(&'static str, Option<OsString>)>,
    _turn: MutexGuard<'static, ()>,
}

impl Home {
    pub fn new() -> std::io::Result<Home> {
        let turn = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let root = std::env::temp_dir().join(format!("snapset-home-{}-{stamp:x}", std::process::id()));
        let dirs = [("HOME", "home"), ("XDG_CONFIG_HOME", "home/.config"), ("XDG_DATA_HOME", "home/.local/share"), ("XDG_CACHE_HOME", "home/.cache"), ("XDG_STATE_HOME", "home/.local/state"), ("XDG_RUNTIME_DIR", "run"), ("TMPDIR", "tmp")];
        for (_, d) in dirs {
            std::fs::create_dir_all(root.join(d))?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(root.join("run"), std::fs::Permissions::from_mode(0o700))?;
        }
        let saved = VARS.iter().map(|v| (*v, std::env::var_os(v))).collect();
        for (var, d) in dirs {
            // SAFETY: homes take turns behind LOCK; see the note on `Home` about other threads.
            unsafe { std::env::set_var(var, root.join(d)) };
        }
        Ok(Home { root, saved, _turn: turn })
    }

    /// The home folder (`HOME`).
    pub fn path(&self) -> PathBuf {
        self.root.join("home")
    }

    pub fn config(&self) -> PathBuf {
        self.root.join("home/.config")
    }

    pub fn data(&self) -> PathBuf {
        self.root.join("home/.local/share")
    }

    pub fn cache(&self) -> PathBuf {
        self.root.join("home/.cache")
    }

    /// Write a file under the home folder (`rel` is relative to it), making its folders: the
    /// settings and sample data an app starts with.
    pub fn write(&self, rel: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> std::io::Result<PathBuf> {
        let rel = rel.as_ref();
        if rel.is_absolute() || rel.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("{} isn't inside the home folder", rel.display())));
        }
        let p = self.path().join(rel);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(&p, contents)?;
        Ok(p)
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        for (var, value) in &self.saved {
            // SAFETY: as in `Home::new`; this home still holds its turn.
            unsafe {
                match value {
                    Some(v) => std::env::set_var(var, v),
                    None => std::env::remove_var(var),
                }
            }
        }
        if std::env::var_os("SNAPSET_KEEP").is_none_or(|v| v.is_empty() || v == "0") {
            let _ = std::fs::remove_dir_all(&self.root);
        } else {
            eprintln!("snapset: kept {}", self.root.display());
        }
    }
}
