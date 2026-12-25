//! What an app had open, kept so it opens the same again when the desktop reopens the
//! session's windows after a login.
//!
//! An app calls [save] as what it has open changes (its folders, its files), and [restore]
//! as it starts with nothing asked of it. The desktop says when a start is one of those: it
//! starts the app with `RIVET_SESSION_RESTORE` set (Softcore does, for the apps that were open
//! when the session ended). Started any other way, [restore] gives nothing and the app opens as
//! it always does.
//!
//! The list is one line per thing in `$XDG_STATE_HOME/rivet-session/APP`, in the app's own
//! words: a path, or a path with something before it.

use std::path::{Path, PathBuf};

use crate::places;

/// Set by the desktop for an app it starts to put a session back.
pub const RESTORE: &str = "RIVET_SESSION_RESTORE";

fn file_in(dir: &Path, app: &str) -> PathBuf {
    dir.join("rivet-session").join(app)
}

/// Keep what `app` has open now, in the order it has it. Lines can't hold a line break, so a
/// thing with one in it is left out.
pub fn save(app: &str, open: &[String]) -> std::io::Result<()> {
    save_in(&places::state_home(), app, open)
}

fn save_in(dir: &Path, app: &str, open: &[String]) -> std::io::Result<()> {
    let file = file_in(dir, app);
    let text: String = open.iter().filter(|l| !l.is_empty() && !l.contains(['\n', '\r'])).map(|l| format!("{l}\n")).collect();
    if std::fs::read_to_string(&file).is_ok_and(|was| was == text) {
        return Ok(());
    }
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // Written beside it and moved over, so a start never reads half a list.
    let part = file.with_extension("part");
    std::fs::write(&part, text)?;
    std::fs::rename(&part, &file)
}

/// What `app` last kept, whoever started it.
pub fn kept(app: &str) -> Vec<String> {
    kept_in(&places::state_home(), app)
}

fn kept_in(dir: &Path, app: &str) -> Vec<String> {
    std::fs::read_to_string(file_in(dir, app)).map(|t| t.lines().filter(|l| !l.is_empty()).map(str::to_string).collect()).unwrap_or_default()
}

/// Whether the desktop started this program to put a session back.
pub fn restoring() -> bool {
    std::env::var_os(RESTORE).is_some_and(|v| !v.is_empty() && v != "0")
}

/// What `app` had open when the session ended, when the desktop started it to put that
/// session back; None on any other start, and when it had nothing open.
pub fn restore(app: &str) -> Option<Vec<String>> {
    if !restoring() {
        return None;
    }
    Some(kept(app)).filter(|k| !k.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_open_is_kept_in_order() {
        let dir = std::env::temp_dir().join(format!("rivet-session-check-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(kept_in(&dir, "rivet-files").is_empty());
        save_in(&dir, "rivet-files", &["/home/sam/Pictures".into(), "bad\nline".into(), "/home/sam/Music".into()]).unwrap();
        assert_eq!(kept_in(&dir, "rivet-files"), ["/home/sam/Pictures", "/home/sam/Music"]);
        save_in(&dir, "rivet-files", &[]).unwrap();
        assert!(kept_in(&dir, "rivet-files").is_empty());
        assert!(kept_in(&dir, "rivet-edit").is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
