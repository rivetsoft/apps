//! Small pieces of text every app shows the same way: a size in bytes, and a path with the home
//! folder written as `~`.

use std::path::{Path, PathBuf};

/// A size as people read it, in powers of 1000 as file managers show them: "1 byte",
/// "512 bytes", "1.2 kB", "340.0 MB".
pub fn human_size(n: u64) -> String {
    const UNITS: [&str; 5] = ["kB", "MB", "GB", "TB", "PB"];
    if n < 1000 {
        return if n == 1 { "1 byte".into() } else { format!("{n} bytes") };
    }
    let (mut v, mut i) = (n as f64 / 1000.0, 0);
    while v >= 999.95 && i < UNITS.len() - 1 {
        v /= 1000.0;
        i += 1;
    }
    format!("{v:.1} {}", UNITS[i])
}

/// A path as it's shown: the home folder as `~`, anything under it as `~/…`, and anything else
/// as it is.
pub fn tidy_path(p: &Path) -> String {
    tidy_under(p, &crate::places::home())
}

/// A path typed with `~` or `~/…` made whole again (the other way from `tidy_path`). Anything
/// else, including `~name`, is taken as it is.
pub fn expand_home(typed: &str) -> PathBuf {
    expand_under(typed, &crate::places::home())
}

fn tidy_under(p: &Path, home: &Path) -> String {
    if home.as_os_str().is_empty() || home == Path::new("/") {
        return p.display().to_string();
    }
    match p.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".into(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => p.display().to_string(),
    }
}

fn expand_under(typed: &str, home: &Path) -> PathBuf {
    match typed.strip_prefix('~') {
        Some("") => home.to_path_buf(),
        Some(rest) if rest.starts_with('/') => home.join(rest.trim_start_matches('/')),
        _ => PathBuf::from(typed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(human_size(0), "0 bytes");
        assert_eq!(human_size(1), "1 byte");
        assert_eq!(human_size(999), "999 bytes");
        assert_eq!(human_size(1000), "1.0 kB");
        assert_eq!(human_size(1234), "1.2 kB");
        assert_eq!(human_size(1_234_567), "1.2 MB");
        assert_eq!(human_size(340_000_000), "340.0 MB");
        assert_eq!(human_size(999_999), "1.0 MB");
        assert_eq!(human_size(5_000_000_000_000_000_000), "5000.0 PB");
    }

    #[test]
    fn paths_from_home() {
        let home = Path::new("/home/sam");
        assert_eq!(tidy_under(Path::new("/home/sam"), home), "~");
        assert_eq!(tidy_under(Path::new("/home/sam/"), home), "~");
        assert_eq!(tidy_under(Path::new("/home/sam/Documents/a b.txt"), home), "~/Documents/a b.txt");
        assert_eq!(tidy_under(Path::new("/home/samantha/x"), home), "/home/samantha/x");
        assert_eq!(tidy_under(Path::new("/etc/hosts"), home), "/etc/hosts");
        assert_eq!(tidy_under(Path::new("/etc/hosts"), Path::new("")), "/etc/hosts");
        assert_eq!(tidy_under(Path::new("/etc/hosts"), Path::new("/")), "/etc/hosts");
    }

    #[test]
    fn typed_paths() {
        let home = Path::new("/home/sam");
        assert_eq!(expand_under("~", home), PathBuf::from("/home/sam"));
        assert_eq!(expand_under("~/", home), PathBuf::from("/home/sam/"));
        assert_eq!(expand_under("~/Music", home), PathBuf::from("/home/sam/Music"));
        assert_eq!(expand_under("~alex/x", home), PathBuf::from("~alex/x"));
        assert_eq!(expand_under("/tmp", home), PathBuf::from("/tmp"));
        for p in ["/home/sam", "/home/sam/a/b", "/srv/x"] {
            assert_eq!(expand_under(&tidy_under(Path::new(p), home), home), PathBuf::from(p));
        }
    }
}
