//! Secrets in the desktop's keyring (GNOME Keyring, KWallet, KeePassXC…), through the Secret
//! Service and libsecret's `secret-tool`. Secrets travel over stdin and stdout, never on a command
//! line, and are never written to an app's own files. An app names its secrets by attributes
//! (`service=rivet-ftp connection=home kind=password`).

use std::io::Write;
use std::process::{Command, Stdio};

/// A folder standing in for the keyring, for tests: `RIVET_TEST_KEYRING`. Each secret is a file
/// named by its attributes. Never set outside tests: the secrets are plain files.
fn test_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("RIVET_TEST_KEYRING").filter(|d| !d.is_empty()).map(std::path::PathBuf::from)
}

fn test_file(dir: &std::path::Path, attrs: &[(&str, &str)]) -> std::path::PathBuf {
    let mut pairs: Vec<String> = attrs.iter().map(|(k, v)| format!("{k}={v}")).collect();
    pairs.sort();
    let name: String = pairs.join("&").chars().map(|c| if c.is_ascii_alphanumeric() || "=&-_.@".contains(c) { c } else { '_' }).collect();
    dir.join(name)
}

/// Whether a keyring can be used here (`secret-tool` is installed).
pub fn available() -> bool {
    if test_dir().is_some() {
        return true;
    }
    Command::new("secret-tool").arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok()
}

fn flat<'a>(attrs: &'a [(&'a str, &'a str)]) -> impl Iterator<Item = &'a str> {
    attrs.iter().flat_map(|(k, v)| [*k, *v])
}

/// The secret with these attributes, if there is one.
pub fn lookup(attrs: &[(&str, &str)]) -> Option<String> {
    if let Some(d) = test_dir() {
        return std::fs::read_to_string(test_file(&d, attrs)).ok().filter(|s| !s.is_empty());
    }
    let out = Command::new("secret-tool").arg("lookup").args(flat(attrs)).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8(out.stdout).ok()?;
    let s = s.strip_suffix('\n').unwrap_or(&s).to_string();
    (!s.is_empty()).then_some(s)
}

/// Store (or replace) a secret, shown in the keyring as `label`.
pub fn store(label: &str, attrs: &[(&str, &str)], secret: &str) -> Result<(), String> {
    if let Some(d) = test_dir() {
        let _ = label;
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        return std::fs::write(test_file(&d, attrs), secret).map_err(|e| e.to_string());
    }
    let mut child = Command::new("secret-tool").args(["store", "--label", label]).args(flat(attrs)).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().map_err(|_| "Saving passwords needs secret-tool (from libsecret) and a keyring.".to_string())?;
    child.stdin.take().ok_or("no stdin")?.write_all(secret.as_bytes()).map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(err.lines().next().map(str::to_string).filter(|l| !l.is_empty()).unwrap_or_else(|| "The keyring didn't accept it.".into()))
    }
}

/// Forget the secret with these attributes.
pub fn clear(attrs: &[(&str, &str)]) {
    if let Some(d) = test_dir() {
        let _ = std::fs::remove_file(test_file(&d, attrs));
        return;
    }
    let _ = Command::new("secret-tool").arg("clear").args(flat(attrs)).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}
