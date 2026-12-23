//! Apps kept at the version they have: their updates are left out of every update count and
//! of Update All, in Rivet Manager, its tray and rivetctl alike, until they're let go again. Kept
//! in `~/.config/rivet-manager/pins` as `files=0.6.0` lines, next to the channels. Rivet Manager
//! 0.4 and older don't read that file, so they still offer the update.

use std::collections::HashMap;
use std::os::fd::AsRawFd;
use std::path::PathBuf;

use crate::releases::Version;

pub fn path() -> PathBuf {
    crate::paths::config().join("pins")
}

fn parse(text: &str) -> HashMap<String, Version> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .filter_map(|(k, v)| Some((k.trim().to_string(), Version::parse(v)?)))
        .filter(|(k, _)| !k.is_empty())
        .collect()
}

fn text(all: &HashMap<String, Version>) -> String {
    let mut ids: Vec<&String> = all.keys().collect();
    ids.sort();
    ids.into_iter()
        .map(|k| format!("{k}={}\n", all[k]))
        .collect()
}

/// Every app kept at a version, by id. Checks (`RIVET_WELCOME_INSTALLED`) read
/// `RIVET_WELCOME_PINS` (`files=0.6.0,notes=0.1.0`) instead, so a screenshot doesn't depend on
/// this computer.
pub fn all() -> HashMap<String, Version> {
    if std::env::var_os("RIVET_WELCOME_INSTALLED").is_some() {
        return parse(
            &std::env::var("RIVET_WELCOME_PINS")
                .unwrap_or_default()
                .replace(',', "\n"),
        );
    }
    std::fs::read_to_string(path())
        .map(|t| parse(&t))
        .unwrap_or_default()
}

/// Keep the app at `v`, or (None) let it update again. Taken under the app's lock, so it can't
/// change while Rivet Manager or rivetctl is installing that app.
pub fn set(id: &str, v: Option<&Version>) -> Result<(), String> {
    let _app = crate::install::lock(id)?;
    write(id, v)
}

/// Forget an app's version once it's removed, so installing it again brings the newest.
pub fn forget(id: &str) -> Result<(), String> {
    if !all().contains_key(id) {
        return Ok(());
    }
    write(id, None)
}

/// The file read, changed and written back while no other program does the same: two apps kept
/// at once from two programs both stay kept.
fn write(id: &str, v: Option<&Version>) -> Result<(), String> {
    let p = path();
    let dir = p.parent().map(PathBuf::from).unwrap_or_default();
    std::fs::create_dir_all(&dir).map_err(|e| rivet_i18n::t!("error-make-folder", path = dir.display().to_string(), error = e.to_string()))?;
    let guard = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join(".pins.lock"))
        .map_err(|e| rivet_i18n::t!("error-pin-lock", path = p.display().to_string(), error = e.to_string()))?;
    // SAFETY: flock on a file descriptor this File owns; it lets go when the File is dropped.
    unsafe { libc::flock(guard.as_raw_fd(), libc::LOCK_EX) };
    let mut all = std::fs::read_to_string(&p)
        .map(|t| parse(&t))
        .unwrap_or_default();
    match v {
        Some(v) => all.insert(id.to_string(), v.clone()),
        None => all.remove(id),
    };
    let tmp = p.with_extension(format!("part-{}", std::process::id()));
    std::fs::write(&tmp, text(&all))
        .and_then(|()| std::fs::rename(&tmp, &p))
        .map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            rivet_i18n::t!("error-write", path = p.display().to_string(), error = e.to_string())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_round_trip_and_skip_what_they_dont_know() {
        let all = parse("files=0.6.0\nnotes=edge\n=0.1.0\njunk\nsoftcore=0.2.0-alpha.1\n");
        assert_eq!(all.len(), 2);
        assert_eq!(all["files"], Version::parse("0.6.0").unwrap());
        assert_eq!(parse(&text(&all)), all);
        assert_eq!(text(&all), "files=0.6.0\nsoftcore=0.2.0-alpha.1\n");
    }
}
