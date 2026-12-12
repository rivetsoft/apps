//! Which journal bullets are folded, kept by Notes (in `~/.local/state/rivet-notes/folds`)
//! rather than in the notes, so the Markdown stays as written. Each note's folds are listed
//! under its path, by the keys [`crate::outline::keys`] gives its bullets.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Folds {
    /// Each note's bullets folded (true) or opened (false: one Logseq marked folded).
    notes: BTreeMap<PathBuf, BTreeMap<String, bool>>,
    file: Option<PathBuf>,
}

impl Folds {
    pub fn path() -> PathBuf {
        rivet_xdg::places::state_home().join("rivet-notes").join("folds")
    }

    /// The folds kept in `file` (none when it isn't there yet).
    pub fn load(file: PathBuf) -> Folds {
        let mut f = Folds::parse(&std::fs::read_to_string(&file).unwrap_or_default());
        f.file = Some(file);
        f
    }

    /// Lines of `path<TAB>key key -key`.
    fn parse(text: &str) -> Folds {
        let mut notes = BTreeMap::new();
        for l in text.lines() {
            let Some((p, keys)) = l.rsplit_once('\t') else { continue };
            let m: BTreeMap<String, bool> = keys
                .split(' ')
                .filter(|k| !k.is_empty())
                .map(|k| match k.strip_prefix('-') {
                    Some(k) => (k.to_string(), false),
                    None => (k.to_string(), true),
                })
                .collect();
            if !m.is_empty() {
                notes.insert(PathBuf::from(p), m);
            }
        }
        Folds { notes, file: None }
    }

    fn text(&self) -> String {
        let mut s = String::new();
        for (p, m) in &self.notes {
            let keys: Vec<String> = m.iter().map(|(k, f)| if *f { k.clone() } else { format!("-{k}") }).collect();
            s.push_str(&format!("{}\t{}\n", p.display(), keys.join(" ")));
        }
        s
    }

    fn save(&self) {
        let Some(file) = &self.file else { return };
        // Checks and screenshots leave the person's own folds alone.
        if *file == Folds::path() && crate::settings::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = file.with_extension("tmp");
        let _ = std::fs::write(&tmp, self.text()).and_then(|_| std::fs::rename(&tmp, file));
    }

    /// Whether the bullet with this key is folded; `collapsed` is what the note itself says
    /// (Logseq's `collapsed:: true`).
    pub fn folded(&self, note: &Path, key: &str, collapsed: bool) -> bool {
        self.notes.get(note).and_then(|m| m.get(key)).copied().unwrap_or(collapsed)
    }

    /// The keys folded in a note.
    pub fn folded_keys(&self, note: &Path) -> Vec<String> {
        self.notes.get(note).map(|m| m.iter().filter(|(_, f)| **f).map(|(k, _)| k.clone()).collect()).unwrap_or_default()
    }

    /// A note's explicit choices, for drawing it.
    pub fn of(&self, note: &Path) -> BTreeMap<String, bool> {
        self.notes.get(note).cloned().unwrap_or_default()
    }

    /// Fold or open a bullet. `collapsed` is what the note says, so a choice that matches it
    /// isn't kept.
    pub fn set(&mut self, note: &Path, key: &str, folded: bool, collapsed: bool) {
        let m = self.notes.entry(note.to_path_buf()).or_default();
        if folded == collapsed {
            m.remove(key);
        } else {
            m.insert(key.to_string(), folded);
        }
        if m.is_empty() {
            self.notes.remove(note);
        }
        self.save();
    }

    /// Keys that changed (a folded bullet's words were edited).
    pub fn rekey(&mut self, note: &Path, moves: &[(String, String)]) {
        if moves.is_empty() {
            return;
        }
        let Some(m) = self.notes.get_mut(note) else { return };
        for (old, new) in moves {
            if let Some(v) = m.remove(old) {
                m.insert(new.clone(), v);
            }
        }
        self.save();
    }

    /// A note or folder was renamed or moved: its notes keep their folds.
    pub fn moved(&mut self, from: &Path, to: &Path) {
        let moving: Vec<PathBuf> = self.notes.keys().filter(|p| p.starts_with(from)).cloned().collect();
        if moving.is_empty() {
            return;
        }
        for p in moving {
            if let Some(m) = self.notes.remove(&p) {
                let rest = p.strip_prefix(from).unwrap_or(Path::new(""));
                let np = if rest.as_os_str().is_empty() { to.to_path_buf() } else { to.join(rest) };
                self.notes.insert(np, m);
            }
        }
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_by_note_and_followed_on_rename() {
        let dir = std::env::temp_dir().join(format!("rivet-notes-folds-{}", std::process::id()));
        let file = dir.join("folds");
        let mut f = Folds::load(file.clone());
        let note = Path::new("/v/Daily/2026-12-11.md");
        assert!(!f.folded(note, "^abc123", false));
        f.set(note, "^abc123", true, false);
        f.set(note, "00ff-0", false, true);
        f.set(note, "same", false, false);
        let again = Folds::load(file.clone());
        assert!(again.folded(note, "^abc123", false));
        assert!(!again.folded(note, "00ff-0", true));
        assert_eq!(again.folded_keys(note), ["^abc123"]);
        f.moved(Path::new("/v/Daily"), Path::new("/v/Journal"));
        assert!(Folds::load(file.clone()).folded(Path::new("/v/Journal/2026-12-11.md"), "^abc123", false));
        f.rekey(Path::new("/v/Journal/2026-12-11.md"), &[("^abc123".into(), "^def456".into())]);
        assert!(Folds::load(file).folded(Path::new("/v/Journal/2026-12-11.md"), "^def456", false));
        let _ = std::fs::remove_dir_all(dir);
    }
}
