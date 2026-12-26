//! Finding files by their names and what's in them, with no interface.
//!
//! One process indexes: `PROGRAM index …` calls [`serve`], which walks the chosen folders,
//! keeps a size-bounded index in the cache folder, follows changes (inotify on Linux, a walk
//! every ten minutes elsewhere) and answers queries sent to it a line at a time. It is a
//! helper, started and ended by the program that asks ([`Client`]): untrusted documents are
//! parsed outside the asking program, the indexing thread runs at the lowest CPU and disk
//! priority and waits while the computer runs on its battery or is busy, and nothing is
//! installed that outlives the session. Nothing read here leaves the computer: there is no
//! network code in this crate. Design and numbers in `docs/search.md`.

mod budget;
mod client;
mod extract;
pub mod fold;
mod index;
mod query;
mod serve;
mod store;
mod walk;
mod watch;

use std::path::{Path, PathBuf};

pub use client::{Answer, Client};
pub use index::{State, Status};
pub use query::{Hit, worth_asking};
pub use serve::serve;

/// The most the index file holds, unless [`Config::max_bytes`] says otherwise. Past it, new
/// files are found by name only.
pub const MAX_BYTES: u64 = 256 * 1024 * 1024;

/// What to index and where to keep it.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// The folders to index, with everything under them.
    pub roots: Vec<PathBuf>,
    /// Folders left out, with everything under them.
    pub excluded: Vec<PathBuf>,
    /// The index's folder.
    pub dir: PathBuf,
    pub max_bytes: u64,
}

impl Config {
    pub fn new(roots: Vec<PathBuf>, excluded: Vec<PathBuf>) -> Config {
        Config { roots, excluded, dir: default_dir(), max_bytes: MAX_BYTES }
    }

    /// As the helper's arguments, after the word that names it.
    pub fn to_args(&self) -> Vec<String> {
        let mut out = vec!["--dir".to_string(), self.dir.to_string_lossy().into_owned(), "--max-mb".to_string(), (self.max_bytes / (1024 * 1024)).max(1).to_string()];
        for r in &self.roots {
            out.extend(["--root".to_string(), r.to_string_lossy().into_owned()]);
        }
        for x in &self.excluded {
            out.extend(["--exclude".to_string(), x.to_string_lossy().into_owned()]);
        }
        out
    }

    /// From the helper's arguments. None when there is nothing to index or a word isn't known.
    pub fn from_args(args: &[String]) -> Option<Config> {
        let mut c = Config::new(Vec::new(), Vec::new());
        let mut it = args.iter();
        while let Some(a) = it.next() {
            let v = it.next()?;
            match a.as_str() {
                "--dir" => c.dir = PathBuf::from(v),
                "--max-mb" => c.max_bytes = v.parse::<u64>().ok()?.max(1) * 1024 * 1024,
                "--root" => c.roots.push(PathBuf::from(v)),
                "--exclude" => c.excluded.push(PathBuf::from(v)),
                _ => return None,
            }
        }
        (!c.roots.is_empty()).then_some(c)
    }
}

/// The index's folder in the cache folder.
pub fn default_dir() -> PathBuf {
    rivet_xdg::places::cache_home().join("rivet-search")
}

/// The folders indexed before the person adds any: Documents, Desktop and Downloads, where
/// they exist and aren't the home folder itself.
pub fn default_roots() -> Vec<PathBuf> {
    let d = rivet_xdg::places::user_dirs();
    let home = rivet_xdg::places::home();
    let mut out: Vec<PathBuf> = Vec::new();
    for p in [d.documents, d.desktop, d.download].into_iter().flatten() {
        if p != home && p.is_dir() && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// Folders under the home folder that are never indexed, whatever the person chooses: keys,
/// keyrings, password stores, browser and mail profiles, cloud logins, sandboxed apps' data
/// and the caches.
const NEVER: &[&str] = &[
    ".ssh",
    ".gnupg",
    ".pki",
    ".password-store",
    ".local/share/keyrings",
    ".local/share/kwalletd",
    ".local/share/Trash",
    ".mozilla",
    ".thunderbird",
    ".librewolf",
    ".waterfox",
    ".zen",
    ".config/google-chrome",
    ".config/google-chrome-beta",
    ".config/google-chrome-unstable",
    ".config/chromium",
    ".config/BraveSoftware",
    ".config/vivaldi",
    ".config/opera",
    ".config/microsoft-edge",
    ".config/epiphany",
    ".config/falkon",
    ".config/qutebrowser",
    ".config/1Password",
    ".config/Bitwarden",
    ".config/keepassxc",
    ".config/gcloud",
    ".config/rivet-accounts",
    ".aws",
    ".azure",
    ".kube",
    ".docker",
    ".var/app",
    "snap",
    ".cache",
];

/// Folder names that are never entered wherever they are (a copy of a key folder in a backup).
const NEVER_NAMES: &[&str] = &[".ssh", ".gnupg", ".password-store", "keyrings"];

/// Whether a folder is one that's never indexed. `home` is the person's home folder.
pub fn never(path: &Path, home: &Path) -> bool {
    if path.components().any(|c| NEVER_NAMES.iter().any(|n| c.as_os_str() == *n)) {
        return true;
    }
    match path.strip_prefix(home) {
        Ok(rest) => NEVER.iter().any(|n| rest.starts_with(n)),
        Err(_) => false,
    }
}

/// Whether a file's name says it holds a secret: keys, certificates with keys, password
/// databases, encrypted files and `.env` files. Such a file isn't indexed, not even its name.
pub fn secret_name(name: &str) -> bool {
    let low = name.to_lowercase();
    const ENDS: &[&str] = &[".kdbx", ".kdb", ".key", ".pem", ".p12", ".pfx", ".gpg", ".pgp", ".asc", ".age", ".keystore", ".jks", ".ovpn", ".psafe3"];
    const NAMES: &[&str] = &["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519", ".netrc", ".pgpass", "credentials", "secrets"];
    ENDS.iter().any(|e| low.ends_with(e)) || NAMES.contains(&low.as_str()) || low == ".env" || low.starts_with(".env.") || low.starts_with("id_rsa") || low.starts_with("id_ed25519")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_round_trip() {
        let c = Config { roots: vec!["/home/me/Documents".into(), "/home/me/My Notes".into()], excluded: vec!["/home/me/Documents/old".into()], dir: "/tmp/x".into(), max_bytes: 64 * 1024 * 1024 };
        assert_eq!(Config::from_args(&c.to_args()), Some(c));
        assert_eq!(Config::from_args(&["--dir".into(), "/tmp/x".into()]), None);
        assert_eq!(Config::from_args(&["--what".into(), "x".into()]), None);
    }

    #[test]
    fn keys_keyrings_and_browser_profiles_are_never_indexed() {
        let home = Path::new("/home/me");
        for p in [
            ".ssh",
            ".gnupg/private-keys-v1.d",
            ".local/share/keyrings",
            ".mozilla/firefox/abc.default",
            ".config/google-chrome/Default",
            ".config/chromium",
            ".config/BraveSoftware/Brave-Browser",
            ".thunderbird",
            ".var/app/org.mozilla.firefox",
            ".password-store/work",
            "snap/firefox/common",
            ".cache/mozilla",
            "Backups/laptop/.ssh",
            "Backups/keyrings",
        ] {
            assert!(never(&home.join(p), home), "{p}");
        }
        for p in ["Documents", "Documents/ssh notes", "Projects/browser", ".config/rivet-notes"] {
            assert!(!never(&home.join(p), home), "{p}");
        }
        assert!(never(Path::new("/mnt/usb/.ssh"), home));
    }

    #[test]
    fn secret_files_by_name() {
        for n in ["id_rsa", "id_ed25519.pub", "Passwords.kdbx", "server.pem", "site.KEY", ".env", ".env.local", "backup.gpg", "vpn.ovpn"] {
            assert!(secret_name(n), "{n}");
        }
        for n in ["notes.md", "keys to the house.txt", "environment.md", "report.pdf"] {
            assert!(!secret_name(n), "{n}");
        }
    }
}
