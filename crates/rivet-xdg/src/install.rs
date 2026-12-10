//! Whether this copy of a program is installed, or a build someone is working on. A build in a
//! cargo `target` folder, one run with `RIVET_DEV=1`, and one drawing a screenshot are builds:
//! they never put launcher entries, icons, autostart entries or services in the person's
//! folders, which would point those at a program that `cargo clean` deletes. `RIVET_DEV=0` lets a
//! build in a `target` folder write them anyway.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

static MARKED: AtomicBool = AtomicBool::new(false);

/// Count this process as a build from now on (rivet-kit's screenshot mode calls it).
pub fn mark_dev() {
    MARKED.store(true, Ordering::Relaxed);
}

/// Whether this program is a build rather than an installed copy.
pub fn is_dev_build() -> bool {
    if MARKED.load(Ordering::Relaxed) || std::env::args().any(|a| a == "--screenshot") {
        return true;
    }
    match std::env::var("RIVET_DEV").as_deref() {
        Ok("1") => true,
        Ok("0") => false,
        _ => std::env::current_exe().is_ok_and(|p| in_build_folder(&p)),
    }
}

/// For a command that installs something: an error to show when this is a build.
pub fn refuse_dev(what: &str) -> Result<(), String> {
    if is_dev_build() { Err(format!("This is a build, not an installed copy, so it doesn't add {what}. Install it first, or run it with RIVET_DEV=0.")) } else { Ok(()) }
}

fn in_build_folder(exe: &Path) -> bool {
    exe.components().any(|c| c.as_os_str() == "target")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_in_a_target_folder_is_a_build() {
        assert!(in_build_folder(Path::new("/home/a/rivet/apps/target/debug/rivet-recap")));
        assert!(in_build_folder(Path::new("/home/a/rivet/target/x86_64-unknown-linux-gnu/release/rivet-edit")));
        assert!(!in_build_folder(Path::new("/home/a/.local/bin/rivet-recap")));
        assert!(!in_build_folder(Path::new("/usr/bin/rivet-targets")));
    }

    #[test]
    fn a_marked_process_is_a_build() {
        mark_dev();
        assert!(is_dev_build());
        assert!(refuse_dev("a launcher entry").is_err());
    }
}
