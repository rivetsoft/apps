//! Conflict copies in a vault, and resolving them. A copy is the file sync leaves beside a note
//! changed on two devices ("Note (conflict, Laptop, 2026-12-01).md"), found by its name, so one
//! made by any device or any version of Notes resolves the same way.
//!
//! Resolving never loses text: a copy that goes away goes to the Trash, and so does a note's
//! text before another replaces it. Each resolution can be undone, which puts both files back
//! as they were. What changes here syncs like any other edit.

use rivet_i18n::t;
use rivet_merge::compare::{self, Block, Pick, Relation};
use std::path::{Path, PathBuf};

/// A conflict copy and the note it's a copy of.
#[derive(Clone, Debug, PartialEq)]
pub struct Conflict {
    pub copy: PathBuf,
    pub note: PathBuf,
    /// The note's place in the vault, as sync knows it.
    pub note_rel: String,
    /// The device whose text the copy holds, and the day it was made.
    pub device: String,
    pub day: String,
    /// How the note (first) and the copy (second) compare. None when the note is gone.
    pub relation: Option<Relation>,
    /// Each file's time and size when they were compared.
    stamp: [(Option<std::time::SystemTime>, u64); 2],
}

fn stamp(p: &Path) -> (Option<std::time::SystemTime>, u64) {
    let m = std::fs::metadata(p).ok();
    (m.as_ref().and_then(|m| m.modified().ok()), m.map_or(0, |m| m.len()))
}

/// The vault's conflict copies, from its notes' places in it. `before` is the last answer:
/// a pair of files that hasn't changed since isn't read again.
pub fn find(root: &Path, rels: impl Iterator<Item = String>, before: &[Conflict]) -> Vec<Conflict> {
    let mut out = Vec::new();
    for rel in rels {
        let Some(c) = rivet_merge::copy::parse(&rel) else { continue };
        let (copy, note) = (root.join(&rel), root.join(&c.note));
        let now = [stamp(&note), stamp(&copy)];
        if let Some(same) = before.iter().find(|b| b.copy == copy && b.stamp == now) {
            out.push(same.clone());
            continue;
        }
        let relation = match (std::fs::read_to_string(&note), std::fs::read_to_string(&copy)) {
            (Ok(a), Ok(b)) => Some(compare::relation(&a, &b)),
            _ => None,
        };
        out.push(Conflict { copy, note, note_rel: c.note, device: c.device, day: c.day, relation, stamp: now });
    }
    out
}

impl Conflict {
    /// The note's name, as a list shows the conflict.
    pub fn name(&self) -> String {
        self.note.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
    }

    /// What settles it with nothing lost, when something does: the note when it has every line
    /// of the copy, the copy when it has every line of the note or the note is gone.
    pub fn obvious(&self) -> Option<Keep> {
        match self.relation {
            Some(Relation::Same | Relation::FirstHasAll) => Some(Keep::Note),
            Some(Relation::SecondHasAll) | None => Some(Keep::Copy),
            Some(Relation::Differ) => None,
        }
    }
}

/// What to keep of a note and its copy.
#[derive(Clone, Debug, PartialEq)]
pub enum Keep {
    /// The note as it is; the copy goes to the Trash.
    Note,
    /// The copy's text as the note; the note's earlier text goes to the Trash.
    Copy,
    /// Both: the copy becomes an ordinary note beside the first.
    Both,
    /// A text put together from parts of each; both earlier texts go to the Trash.
    Parts(String),
}

/// How to put back what a resolution changed: each file it touched, with the bytes it had
/// (None for a file that wasn't there).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Undo(Vec<(PathBuf, Option<Vec<u8>>)>);

impl Undo {
    /// Undo for files about to change: each with its bytes before (None: it didn't exist).
    pub fn new(files: Vec<(PathBuf, Option<Vec<u8>>)>) -> Self {
        Undo(files)
    }

    /// Puts every file back as it was.
    pub fn undo(&self) -> Result<(), String> {
        for (p, bytes) in &self.0 {
            match bytes {
                Some(b) => std::fs::write(p, b).map_err(|e| t!("conflict-put-back-failed", name = name_of(p), error = e.to_string()))?,
                None if p.exists() => std::fs::remove_file(p).map_err(|e| t!("conflict-put-back-failed", name = name_of(p), error = e.to_string()))?,
                None => {}
            }
        }
        Ok(())
    }

    /// This and another, undone together.
    pub fn and(mut self, other: Undo) -> Undo {
        self.0.extend(other.0);
        self
    }
}

fn name_of(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Moves a file to the Trash, remembering its bytes. A file that isn't there is left out.
fn trash(p: &Path) -> Result<Undo, String> {
    let Ok(bytes) = std::fs::read(p) else { return Ok(Undo(vec![(p.to_path_buf(), None)])) };
    rivet_xdg::trash::trash(p).map_err(|e| t!("conflict-trash-failed", name = name_of(p), error = e.to_string()))?;
    Ok(Undo(vec![(p.to_path_buf(), Some(bytes))]))
}

/// Resolves a conflict. Gives how to undo it, and where the kept text is.
pub fn resolve(c: &Conflict, keep: &Keep) -> Result<(Undo, PathBuf), String> {
    let write = |text: &[u8]| std::fs::write(&c.note, text).map_err(|e| t!("conflict-save-failed", name = name_of(&c.note), error = e.to_string()));
    match keep {
        Keep::Note => Ok((trash(&c.copy)?, c.note.clone())),
        Keep::Copy => {
            let text = std::fs::read(&c.copy).map_err(|e| t!("conflict-read-failed", name = name_of(&c.copy), error = e.to_string()))?;
            let undo = trash(&c.note)?;
            write(&text)?;
            Ok((undo.and(trash(&c.copy)?), c.note.clone()))
        }
        Keep::Both => {
            let dir = c.copy.parent().unwrap_or(Path::new(""));
            let parsed = rivet_merge::copy::Copy { note: name_of(&c.note), device: c.device.clone(), day: c.day.clone() };
            let to = dir.join(rivet_merge::copy::kept(&parsed, &|n| dir.join(n).exists()));
            let bytes = std::fs::read(&c.copy).map_err(|e| t!("conflict-read-failed", name = name_of(&c.copy), error = e.to_string()))?;
            std::fs::rename(&c.copy, &to).map_err(|e| t!("conflict-rename-failed", name = name_of(&c.copy), error = e.to_string()))?;
            Ok((Undo(vec![(c.copy.clone(), Some(bytes)), (to.clone(), None)]), to))
        }
        Keep::Parts(text) => {
            let undo = trash(&c.note)?;
            write(text.as_bytes())?;
            Ok((undo.and(trash(&c.copy)?), c.note.clone()))
        }
    }
}

/// A note and its copy side by side, while the person chooses: both texts, their blocks, and
/// for each differing block which sides are ticked.
pub struct Compare {
    pub conflict: Conflict,
    pub note: String,
    pub copy: String,
    pub blocks: Vec<Block>,
    /// For each differing block, in order: whether the note's side is kept, and the copy's.
    pub ticks: Vec<(bool, bool)>,
}

impl Compare {
    pub fn open(c: &Conflict) -> Result<Compare, String> {
        let read = |p: &Path| std::fs::read_to_string(p).map_err(|e| t!("conflict-read-failed", name = name_of(p), error = e.to_string()));
        let (note, copy) = (read(&c.note)?, read(&c.copy)?);
        let blocks = compare::blocks(&note, &copy);
        let ticks = vec![(false, false); blocks.iter().filter(|b| !b.same).count()];
        Ok(Compare { conflict: c.clone(), note, copy, blocks, ticks })
    }

    /// The text the ticks make, once every differing block has one.
    pub fn chosen(&self) -> Option<String> {
        let picks: Option<Vec<Pick>> = self
            .ticks
            .iter()
            .map(|t| match t {
                (true, true) => Some(Pick::Both),
                (true, false) => Some(Pick::First),
                (false, true) => Some(Pick::Second),
                (false, false) => None,
            })
            .collect();
        Some(compare::picked(&self.note, &self.copy, &self.blocks, &picks?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Trash is found through the environment, so one test at a time has it.
    static TRASH: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// A vault of the test's own, with the Trash beside it.
    fn vault(name: &str, files: &[(&str, &str)]) -> (PathBuf, std::sync::MutexGuard<'static, ()>) {
        let guard = TRASH.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = std::env::temp_dir().join(format!("rivet-notes-conflicts-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        unsafe {
            std::env::set_var("XDG_DATA_HOME", tmp.join("data"));
        }
        let root = tmp.join("Notes");
        for (rel, text) in files {
            std::fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
            std::fs::write(root.join(rel), text).unwrap();
        }
        (root, guard)
    }

    fn found(root: &Path) -> Vec<Conflict> {
        let rels = crate::vault::scan(root).into_iter().map(|n| n.rel);
        find(root, rels, &[])
    }

    fn read(root: &Path, rel: &str) -> Option<String> {
        std::fs::read_to_string(root.join(rel)).ok()
    }

    fn trashed(root: &Path) -> Vec<String> {
        let dir = root.parent().unwrap().join("data/Trash/files");
        let mut all: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| std::fs::read_to_string(e.path()).ok()).collect();
        all.sort();
        all
    }

    const COPY: &str = "Plans/Q1 (conflict, Desk, 2026-12-01).md";

    #[test]
    fn copies_are_found_by_name_with_how_they_compare() {
        let (root, _trash) = vault(
            "find",
            &[
                ("Plans/Q1.md", "# Q1\nShip sync\n"),
                (COPY, "# Q1\nShip sync by Friday\n"),
                ("Same.md", "a\nb\n"),
                ("Same (conflict, Desk, 2026-12-01).md", "a\r\nb\r\n"),
                ("More.md", "a\nb\nc\n"),
                ("More (conflict, Phone, 2026-12-02).md", "a\nc\n"),
                ("Less.md", "a\n"),
                ("Less (conflict, Phone, 2026-12-02 2).md", "a\nb\n"),
                ("Gone (conflict, Phone, 2026-12-02).md", "left alone\n"),
                ("Not one (conflict).md", "an ordinary note\n"),
            ],
        );
        let all = found(&root);
        let by = |name: &str| all.iter().find(|c| c.name() == name).unwrap_or_else(|| panic!("{name}"));
        assert_eq!(all.len(), 5);
        assert_eq!((by("Q1").relation, by("Q1").obvious(), by("Q1").device.as_str(), by("Q1").note_rel.as_str()), (Some(Relation::Differ), None, "Desk", "Plans/Q1.md"));
        assert_eq!((by("Same").relation, by("Same").obvious()), (Some(Relation::Same), Some(Keep::Note)));
        assert_eq!((by("More").relation, by("More").obvious()), (Some(Relation::FirstHasAll), Some(Keep::Note)));
        assert_eq!((by("Less").relation, by("Less").obvious()), (Some(Relation::SecondHasAll), Some(Keep::Copy)));
        assert_eq!((by("Gone").relation, by("Gone").obvious()), (None, Some(Keep::Copy)));
        // A pair that hasn't changed isn't read again; one that has is.
        std::fs::write(root.join("More.md"), "a\nb\n").unwrap();
        let again = find(&root, crate::vault::scan(&root).into_iter().map(|n| n.rel), &all);
        assert_eq!(again.iter().find(|c| c.name() == "More").unwrap().relation, Some(Relation::Differ));
        assert_eq!(again.iter().find(|c| c.name() == "Q1"), Some(by("Q1")));
    }

    #[test]
    fn keeping_the_note_or_the_copy_puts_the_other_in_the_trash_and_undo_brings_both_back() {
        let (root, _trash) = vault("keep", &[("Plans/Q1.md", "# Q1\nShip sync\n"), (COPY, "# Q1\nShip sync by Friday\n")]);
        let c = found(&root).remove(0);
        let (undo, at) = resolve(&c, &Keep::Note).unwrap();
        assert_eq!((at, read(&root, "Plans/Q1.md").as_deref(), read(&root, COPY)), (root.join("Plans/Q1.md"), Some("# Q1\nShip sync\n"), None));
        assert_eq!(trashed(&root), vec!["# Q1\nShip sync by Friday\n"]);
        assert!(found(&root).is_empty(), "the conflict is gone");
        undo.undo().unwrap();
        assert_eq!((read(&root, "Plans/Q1.md").as_deref(), read(&root, COPY).as_deref()), (Some("# Q1\nShip sync\n"), Some("# Q1\nShip sync by Friday\n")));

        let (undo, _) = resolve(&c, &Keep::Copy).unwrap();
        assert_eq!((read(&root, "Plans/Q1.md").as_deref(), read(&root, COPY)), (Some("# Q1\nShip sync by Friday\n"), None));
        assert!(trashed(&root).contains(&"# Q1\nShip sync\n".to_string()), "the note's earlier text is in the Trash");
        undo.undo().unwrap();
        assert_eq!((read(&root, "Plans/Q1.md").as_deref(), read(&root, COPY).as_deref()), (Some("# Q1\nShip sync\n"), Some("# Q1\nShip sync by Friday\n")));
    }

    #[test]
    fn keeping_both_makes_the_copy_an_ordinary_note() {
        let (root, _trash) = vault("both", &[("Plans/Q1.md", "# Q1\nShip sync\n"), (COPY, "# Q1\nShip sync by Friday\n")]);
        let c = found(&root).remove(0);
        let (undo, at) = resolve(&c, &Keep::Both).unwrap();
        assert_eq!(at, root.join("Plans/Q1 (copy from Desk).md"));
        assert_eq!((read(&root, "Plans/Q1.md").as_deref(), read(&root, "Plans/Q1 (copy from Desk).md").as_deref(), read(&root, COPY)), (Some("# Q1\nShip sync\n"), Some("# Q1\nShip sync by Friday\n"), None));
        assert!(found(&root).is_empty() && trashed(&root).is_empty());
        undo.undo().unwrap();
        assert_eq!((read(&root, "Plans/Q1 (copy from Desk).md"), read(&root, COPY).as_deref()), (None, Some("# Q1\nShip sync by Friday\n")));
    }

    #[test]
    fn parts_of_each_make_the_note_once_every_block_has_a_choice() {
        let (root, _trash) = vault("parts", &[("Plans/Q1.md", "# Q1\nShip sync\nThen the merge\n"), (COPY, "# Q1\nShip sync by Friday\nThen the merge\nThen settings\n")]);
        let c = found(&root).remove(0);
        let mut cmp = Compare::open(&c).unwrap();
        assert_eq!((cmp.ticks.len(), cmp.chosen()), (2, None));
        cmp.ticks = vec![(true, false), (false, false)];
        assert_eq!(cmp.chosen(), None, "one block still has no choice");
        cmp.ticks = vec![(true, true), (false, true)];
        let text = cmp.chosen().unwrap();
        assert_eq!(text, "# Q1\nShip sync\nShip sync by Friday\nThen the merge\nThen settings\n");
        let (undo, _) = resolve(&c, &Keep::Parts(text.clone())).unwrap();
        assert_eq!((read(&root, "Plans/Q1.md"), read(&root, COPY)), (Some(text), None));
        assert_eq!(trashed(&root), vec!["# Q1\nShip sync\nThen the merge\n", "# Q1\nShip sync by Friday\nThen the merge\nThen settings\n"], "both earlier texts are in the Trash");
        undo.undo().unwrap();
        let back = found(&root);
        assert_eq!((back.len(), &back[0].copy, back[0].relation), (1, &c.copy, c.relation), "the conflict is back as it was");
    }

    #[test]
    fn a_copy_whose_note_is_gone_becomes_the_note() {
        let (root, _trash) = vault("gone", &[(COPY, "# Q1\nShip sync by Friday\n")]);
        let c = found(&root).remove(0);
        let (undo, at) = resolve(&c, &c.obvious().unwrap()).unwrap();
        assert_eq!((at, read(&root, "Plans/Q1.md").as_deref(), read(&root, COPY)), (root.join("Plans/Q1.md"), Some("# Q1\nShip sync by Friday\n"), None));
        undo.undo().unwrap();
        assert_eq!((read(&root, "Plans/Q1.md"), read(&root, COPY).as_deref()), (None, Some("# Q1\nShip sync by Friday\n")));
    }
}
