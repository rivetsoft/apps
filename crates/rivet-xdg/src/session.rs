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
//! words: a path, or a path with something before it. An app can run more than once, so each
//! run also keeps its own list in `APP@INSTANCE` ([instance]). The desktop keeps the instance
//! with each window and gives it as the value of `RIVET_SESSION_RESTORE`, so every copy it
//! starts again reads its own list. Without one, the list the last run wrote is used.

use std::path::{Path, PathBuf};

use crate::places;

/// Set by the desktop for an app it starts to put a session back.
pub const RESTORE: &str = "RIVET_SESSION_RESTORE";

fn file_in(dir: &Path, app: &str) -> PathBuf {
    dir.join("rivet-session").join(app)
}

/// How many runs' own lists are kept for an app.
const RUNS_KEPT: usize = 16;

/// A name for the running process `pid` that a later process given the same number doesn't
/// share: the number and, where it can be read, when the process started.
pub fn instance(pid: u32) -> String {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
    // The name, in brackets, can hold spaces: the fields are counted from after it.
    let started = stat.rsplit_once(')').and_then(|(_, rest)| rest.split_whitespace().nth(19));
    started.map_or_else(|| pid.to_string(), |s| format!("{pid}-{s}"))
}

/// Keep what `app` has open now, in the order it has it. Lines can't hold a line break, so a
/// thing with one in it is left out.
pub fn save(app: &str, open: &[String]) -> std::io::Result<()> {
    let dir = places::state_home();
    save_in(&dir, app, open)?;
    save_in(&dir, &format!("{app}@{}", instance(std::process::id())), open)?;
    prune_in(&dir, app);
    Ok(())
}

/// Drop the oldest lists of runs that are over, past `RUNS_KEPT`.
fn prune_in(dir: &Path, app: &str) {
    let own = format!("{app}@");
    let Ok(entries) = std::fs::read_dir(dir.join("rivet-session")) else { return };
    let mut runs: Vec<_> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let run = name.strip_prefix(&own)?;
            let pid: u32 = run.split('-').next()?.parse().ok()?;
            if instance(pid) == run {
                return None;
            }
            Some((e.metadata().ok()?.modified().ok()?, e.path()))
        })
        .collect();
    runs.sort();
    for (_, file) in runs.iter().take(runs.len().saturating_sub(RUNS_KEPT)) {
        let _ = std::fs::remove_file(file);
    }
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
    let run = std::env::var(RESTORE).unwrap_or_default();
    Some(restore_in(&places::state_home(), app, &run)).filter(|k| !k.is_empty())
}

/// The list the run `run` of `app` kept, else the last one any run wrote.
fn restore_in(dir: &Path, app: &str, run: &str) -> Vec<String> {
    let own = format!("{app}@{run}");
    let named = !run.contains(['/', '\\']) && file_in(dir, &own).is_file();
    kept_in(dir, if named { &own } else { app })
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

    #[test]
    fn each_run_gets_its_own_list_back() {
        let dir = std::env::temp_dir().join(format!("rivet-session-runs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        save_in(&dir, "rivet-files@7-100", &["tab /home/sam/Music".into()]).unwrap();
        save_in(&dir, "rivet-files", &["tab /home/sam/Pictures".into()]).unwrap();
        assert_eq!(restore_in(&dir, "rivet-files", "7-100"), ["tab /home/sam/Music"]);
        // A desktop that names no run, or one with no list, gives the last one written.
        assert_eq!(restore_in(&dir, "rivet-files", "1"), ["tab /home/sam/Pictures"]);
        assert_eq!(restore_in(&dir, "rivet-files", "../x"), ["tab /home/sam/Pictures"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
