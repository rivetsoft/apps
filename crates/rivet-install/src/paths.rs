//! Where Rivet Manager and rivet-tui keep their files: ~/.config/rivet-manager, ~/.cache/rivet-manager
//! and ~/.local/share/rivet-manager. Rivet Manager was called Rivet Welcome, whose folders were
//! named rivet-welcome. [migrate] moves them over and leaves each old name as a link to the new
//! folder, so an older rivet-tui or Rivet Welcome still reads the same settings and takes the same
//! install locks. Until then, the old folders are read where they are.

use std::path::{Path, PathBuf};

const NAME: &str = "rivet-manager";
const OLD: &str = "rivet-welcome";

pub fn config() -> PathBuf {
    pick(&rivet_xdg::places::config_home())
}

pub fn cache() -> PathBuf {
    pick(&rivet_xdg::places::cache_home())
}

pub fn data() -> PathBuf {
    pick(&rivet_xdg::places::data_home())
}

/// Write a file so a reader never sees half of it and a full disk leaves the one that was there:
/// written beside its place, then moved in.
pub(crate) fn write_whole(p: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = p.with_extension(format!("part-{}", std::process::id()));
    std::fs::write(&tmp, bytes).and_then(|()| std::fs::rename(&tmp, p)).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

/// The folder in `base`: the new one, or the old one while it hasn't moved.
fn pick(base: &Path) -> PathBuf {
    let new = base.join(NAME);
    if !new.exists() && base.join(OLD).exists() {
        return base.join(OLD);
    }
    new
}

/// The tray's sign-in entry, and Rivet Welcome's before it.
pub fn tray_autostart() -> PathBuf {
    rivet_xdg::places::config_home().join("autostart/rivet-manager-tray.desktop")
}

pub fn old_tray_autostart() -> PathBuf {
    rivet_xdg::places::config_home().join("autostart/rivet-welcome-tray.desktop")
}

/// Moves the Rivet Welcome folders to their new names, once. Run by Rivet Manager and rivet-tui
/// when they start, never by a check. A folder that can't be moved is read where it is.
pub fn migrate() {
    for base in [rivet_xdg::places::config_home(), rivet_xdg::places::cache_home(), rivet_xdg::places::data_home()] {
        let _ = migrate_in(&base);
    }
}

fn migrate_in(base: &Path) -> std::io::Result<()> {
    let (new, old) = (base.join(NAME), base.join(OLD));
    let is_folder = std::fs::symlink_metadata(&old).is_ok_and(|m| m.is_dir());
    if !is_folder || new.exists() {
        return Ok(());
    }
    std::fs::rename(&old, &new)?;
    std::os::unix::fs::symlink(NAME, &old)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_folder_moves_once_and_its_name_still_reaches_it() {
        let base = std::env::temp_dir().join(format!("rivet-install-paths-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("rivet-welcome/locks")).unwrap();
        std::fs::write(base.join("rivet-welcome/settings"), "channel=edge\n").unwrap();
        assert_eq!(pick(&base), base.join("rivet-welcome"), "read where it is until it moves");

        migrate_in(&base).unwrap();
        assert_eq!(pick(&base), base.join("rivet-manager"));
        assert_eq!(std::fs::read_to_string(base.join("rivet-manager/settings")).unwrap(), "channel=edge\n");
        assert!(std::fs::symlink_metadata(base.join("rivet-welcome")).unwrap().file_type().is_symlink());
        assert_eq!(std::fs::read_to_string(base.join("rivet-welcome/settings")).unwrap(), "channel=edge\n", "an older rivet-tui reads the same file");
        assert!(base.join("rivet-welcome/locks").is_dir(), "and takes the same locks");

        migrate_in(&base).unwrap();
        assert!(base.join("rivet-manager/settings").exists(), "a second run changes nothing");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_new_computer_gets_the_new_folder() {
        let base = std::env::temp_dir().join(format!("rivet-install-paths-new-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        migrate_in(&base).unwrap();
        assert_eq!(pick(&base), base.join("rivet-manager"));
        assert!(!base.join("rivet-welcome").exists());
    }
}
