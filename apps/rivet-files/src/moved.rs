//! Rivet Files' own files from when its program was `rivet`: settings, filters, the file
//! picker's last folder and setup, and actions, under `rivet` folders. They are copied to the
//! `rivet-files` folders on the first start that finds them missing there, and the old ones stay
//! where they were. `~/.config/rivet/colors.css` and `look`, and `~/.local/state/rivet/ai-off`,
//! belong to every Rivet app and stay too.

use std::path::Path;

use crate::places;

/// The files, under the config, state and data folders.
const CONFIG: &[&str] = &["settings", "filters"];
const STATE: &[&str] = &["picker-folder", "portal-install"];
const DATA: &[&str] = &["actions"];

pub fn carry_over() {
    carry_over_in(&places::config_home(), &places::state_home(), &places::data_home());
}

fn carry_over_in(config: &Path, state: &Path, data: &Path) {
    for (base, names) in [(config, CONFIG), (state, STATE), (data, DATA)] {
        for name in names {
            copy_missing(&base.join("rivet").join(name), &base.join("rivet-files").join(name));
        }
    }
}

/// Copy a file or a folder to `new` when nothing is there yet.
fn copy_missing(old: &Path, new: &Path) {
    if new.symlink_metadata().is_ok() {
        return;
    }
    if old.is_dir() {
        let Ok(list) = std::fs::read_dir(old) else { return };
        if std::fs::create_dir_all(new).is_err() {
            return;
        }
        for f in list.flatten() {
            copy_missing(&f.path(), &new.join(f.file_name()));
        }
    } else if old.is_file()
        && let Some(dir) = new.parent()
        && std::fs::create_dir_all(dir).is_ok()
    {
        // Copied beside it, then renamed: never half a settings file.
        let tmp = dir.join(format!(".{}.moving-{}", new.file_name().unwrap_or_default().to_string_lossy(), std::process::id()));
        if std::fs::copy(old, &tmp).is_err() || std::fs::rename(&tmp, new).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_files_are_copied_once_and_left_in_place() {
        let root = std::env::temp_dir().join(format!("rivet-files-moved-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (config, state, data) = (root.join("config"), root.join("state"), root.join("data"));
        std::fs::create_dir_all(config.join("rivet")).unwrap();
        std::fs::create_dir_all(state.join("rivet")).unwrap();
        std::fs::create_dir_all(data.join("rivet/actions")).unwrap();
        std::fs::write(config.join("rivet/settings"), "view=list\n").unwrap();
        std::fs::write(config.join("rivet/colors.css"), "@define-color accent #ff0000;\n").unwrap();
        std::fs::write(state.join("rivet/portal-install"), "config=x\n").unwrap();
        std::fs::write(data.join("rivet/actions/zip.action"), "name=Zip\n").unwrap();
        // One already there is never overwritten.
        std::fs::create_dir_all(config.join("rivet-files")).unwrap();
        std::fs::write(config.join("rivet/filters"), "old\n").unwrap();
        std::fs::write(config.join("rivet-files/filters"), "new\n").unwrap();

        carry_over_in(&config, &state, &data);

        let read = |p: &Path| std::fs::read_to_string(p).unwrap();
        assert_eq!(read(&config.join("rivet-files/settings")), "view=list\n");
        assert_eq!(read(&config.join("rivet-files/filters")), "new\n");
        assert_eq!(read(&state.join("rivet-files/portal-install")), "config=x\n");
        assert_eq!(read(&data.join("rivet-files/actions/zip.action")), "name=Zip\n");
        assert!(!state.join("rivet-files/picker-folder").exists(), "nothing to copy, nothing made");
        assert!(!config.join("rivet-files/colors.css").exists(), "every app's colors stay where they are");
        assert!(config.join("rivet/settings").is_file() && data.join("rivet/actions/zip.action").is_file(), "the old ones stay");

        // A later start doesn't bring back what the new settings changed.
        std::fs::write(config.join("rivet-files/settings"), "view=icons\n").unwrap();
        carry_over_in(&config, &state, &data);
        assert_eq!(read(&config.join("rivet-files/settings")), "view=icons\n");
        let _ = std::fs::remove_dir_all(&root);
    }
}
