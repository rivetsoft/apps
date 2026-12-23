//! FTPS certificates trusted on first use, the way ssh treats a new server's key: the person
//! checks a fingerprint once, and a different certificate later is a warning. Kept in
//! `~/.config/rivet-ftp/known_certs`, one `server:port SHA256-HEX` line each, beside the
//! connections file. Only certificates no authority vouches for are kept here.

use std::path::{Path, PathBuf};

#[derive(Debug, Default)]
pub struct KnownCerts {
    pub path: PathBuf,
    items: Vec<(String, String)>,
}

/// `example.com:21`, or `[::1]:21`.
fn key(host: &str, port: u16) -> String {
    if host.contains(':') { format!("[{}]:{port}", host.to_ascii_lowercase()) } else { format!("{}:{port}", host.to_ascii_lowercase()) }
}

impl KnownCerts {
    /// `~/.config/rivet-ftp/known_certs`
    pub fn default_path() -> PathBuf {
        rivet_xdg::places::config_home().join("rivet-ftp/known_certs")
    }

    pub fn load() -> KnownCerts {
        KnownCerts::load_from(&KnownCerts::default_path())
    }

    /// A missing file is an empty list; lines that aren't a server and a fingerprint are skipped.
    pub fn load_from(path: &Path) -> KnownCerts {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let items = text
            .lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .filter_map(|l| {
                let (k, fp) = l.split_once(char::is_whitespace)?;
                let fp = fp.trim().to_ascii_lowercase();
                (fp.len() == 64 && fp.bytes().all(|b| b.is_ascii_hexdigit())).then(|| (k.to_string(), fp))
            })
            .collect();
        KnownCerts { path: path.to_path_buf(), items }
    }

    /// The trusted fingerprint for a server, as lower-case hex.
    pub fn get(&self, host: &str, port: u16) -> Option<&str> {
        let k = key(host, port);
        self.items.iter().find(|(i, _)| *i == k).map(|(_, fp)| fp.as_str())
    }

    /// Trust this fingerprint for the server from now on, in place of any other.
    pub fn set(&mut self, host: &str, port: u16, fingerprint: &str) {
        let k = key(host, port);
        self.items.retain(|(i, _)| *i != k);
        self.items.push((k, fingerprint.to_ascii_lowercase()));
    }

    /// Written readable only by you, as the connections file is.
    pub fn save(&self) -> std::io::Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut text = String::from("# FTPS certificates you chose to trust in Rivet FTP: server:port, then the SHA-256 fingerprint.\n");
        for (k, fp) in &self.items {
            text.push_str(&format!("{k} {fp}\n"));
        }
        crate::write_private(&self.path, &text)
    }
}

/// A fingerprint as people compare it: `AB:CD:…`, in two lines of 16 bytes.
pub fn shown(fingerprint: &str) -> String {
    let pairs: Vec<String> = fingerprint.as_bytes().chunks(2).map(|c| String::from_utf8_lossy(c).to_ascii_uppercase()).collect();
    pairs.chunks(16).map(|l| l.join(":")).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_and_replaces_fingerprints() {
        let dir = std::env::temp_dir().join(format!("rivet-known-certs-{}", std::process::id()));
        let path = dir.join("known_certs");
        let mut k = KnownCerts::load_from(&path);
        assert!(k.get("example.com", 21).is_none());
        let (a, b) = ("ab".repeat(32), "CD".repeat(32));
        k.set("Example.com", 21, &a);
        k.set("::1", 990, &a);
        k.set("example.com", 21, &b);
        k.save().unwrap();
        let back = KnownCerts::load_from(&path);
        assert_eq!(back.get("example.com", 21), Some("cd".repeat(32).as_str()));
        assert_eq!(back.get("::1", 990), Some(a.as_str()));
        assert!(back.get("example.com", 990).is_none());
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(shown(&a).lines().count(), 2);
        assert!(shown(&a).starts_with("AB:AB:"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
