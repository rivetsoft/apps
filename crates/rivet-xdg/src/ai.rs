//! Folders kept from AI. A synced item that AI can't see (a Notes vault, a calendar) has a
//! marker file in its folder, written by the app that syncs it after each pass, so programs that
//! hand folders to AI on this computer (a Rivet's computer and its shared folder, Riveting's
//! engines) can tell without asking each app or the server.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

/// The marker's name. It starts with a dot, so the apps' own sync leaves it out.
pub const MARKER: &str = ".rivet-ai-off";

/// How deep, and through how many entries, a folder is searched for a marked folder inside it.
const DEPTH: usize = 4;
const ENTRIES: usize = 4000;

/// Marks `dir` as kept from AI, or takes the mark away, and keeps the list [marked] reads,
/// dropping folders whose marker has gone. Apps call it after each sync, so the list mends itself.
pub fn mark(dir: &Path, off: bool) -> std::io::Result<()> {
    let marker = dir.join(MARKER);
    match (off, marker.exists()) {
        (true, false) => std::fs::write(&marker, "AI providers can't read this folder: it is turned off for AI in Rivet.\n")?,
        (false, true) => std::fs::remove_file(&marker)?,
        _ => {}
    }
    let dir = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let mut list = listed();
    list.retain(|d| *d != dir && is_marked(d));
    if off {
        list.push(dir);
    }
    let file = list_file();
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    static WRITES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let tmp = file.with_extension(format!("new-{}-{}", std::process::id(), WRITES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::write(&tmp, list.iter().map(|d| format!("{}\n", d.display())).collect::<String>())?;
    std::fs::rename(tmp, file)
}

/// Where the folders marked on this computer are listed, one a line, so a program that starts AI
/// (Riveting) can keep it from all of them without searching the disk.
fn list_file() -> PathBuf {
    crate::places::state_home().join("rivet").join("ai-off")
}

fn listed() -> Vec<PathBuf> {
    std::fs::read_to_string(list_file()).unwrap_or_default().lines().filter(|l| !l.is_empty()).map(PathBuf::from).collect()
}

/// The folders on this computer kept from AI: those listed whose marker is still there.
pub fn marked() -> Vec<PathBuf> {
    listed().into_iter().filter(|d| is_marked(d)).collect()
}

/// Whether a folder is marked itself.
pub fn is_marked(dir: &Path) -> bool {
    dir.join(MARKER).is_file()
}

/// The folder kept from AI that `path` is inside, or that is inside `path`, if there is one.
/// Inside is searched a few levels deep, through hidden folders' names but not into them, and
/// gives up after a few thousand entries, so a large folder answers quickly.
pub fn kept_from_ai(path: &Path) -> Option<PathBuf> {
    if let Some(up) = path.ancestors().find(|a| is_marked(a)) {
        return Some(up.to_path_buf());
    }
    let mut queue = VecDeque::from([(path.to_path_buf(), 0)]);
    let mut seen = 0;
    while let Some((dir, depth)) = queue.pop_front() {
        if depth >= DEPTH {
            continue;
        }
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            seen += 1;
            if seen > ENTRIES {
                return None;
            }
            let name = e.file_name();
            if name.to_string_lossy().starts_with('.') || !e.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            if is_marked(&e.path()) {
                return Some(e.path());
            }
            queue.push_back((e.path(), depth + 1));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marked_folder_is_found_above_and_below() {
        let root = std::env::temp_dir().join(format!("rivet-xdg-ai-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let work = root.join("Notes/Work");
        std::fs::create_dir_all(work.join("Plans/2026")).unwrap();
        std::fs::create_dir_all(root.join("Notes/Home")).unwrap();
        assert_eq!(kept_from_ai(&root), None);
        mark(&work, true).unwrap();
        mark(&work, true).unwrap();
        assert!(is_marked(&work));
        assert_eq!(kept_from_ai(&work.join("Plans/2026")), Some(work.clone()), "inside it");
        assert_eq!(kept_from_ai(&work), Some(work.clone()));
        assert_eq!(kept_from_ai(&root), Some(work.clone()), "it is inside");
        assert_eq!(kept_from_ai(&root.join("Notes/Home")), None);
        mark(&work, false).unwrap();
        mark(&work, false).unwrap();
        assert_eq!(kept_from_ai(&root), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_search_down_stops_at_its_depth_and_skips_hidden_folders() {
        let root = std::env::temp_dir().join(format!("rivet-xdg-ai-deep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let deep = root.join("a/b/c/d/e");
        std::fs::create_dir_all(&deep).unwrap();
        mark(&deep, true).unwrap();
        assert_eq!(kept_from_ai(&root), None, "five levels down is past the search");
        assert_eq!(kept_from_ai(&root.join("a")), Some(deep.clone()));
        let hidden = root.join("x/.cache/vault");
        std::fs::create_dir_all(&hidden).unwrap();
        mark(&hidden, true).unwrap();
        assert_eq!(kept_from_ai(&root.join("x")), None, "hidden folders aren't searched");
        let dot = root.join("y/.hidden-vault");
        std::fs::create_dir_all(&dot).unwrap();
        mark(&dot, true).unwrap();
        assert_eq!(kept_from_ai(&dot), Some(dot.clone()), "but a hidden folder given itself is checked");
        let _ = std::fs::remove_dir_all(&root);
    }
}
