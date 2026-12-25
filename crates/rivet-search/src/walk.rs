//! Which files and folders are indexed: what's under the chosen folders, less hidden files
//! and folders, links, the folders the person left out, the ones that are never indexed
//! (`never`), files whose names say they hold secrets, and whatever a `.gitignore` or
//! `.ignore` file at or under a chosen folder leaves out, as git reads them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignore::gitignore::{Gitignore, GitignoreBuilder};

/// The files that say what to leave out.
pub const IGNORE_FILES: [&str; 2] = [".gitignore", ".ignore"];

/// A file found: its path, when it changed (seconds) and its size.
pub type Found = (PathBuf, i64, u64);

pub struct Walker {
    roots: Vec<PathBuf>,
    excluded: Vec<PathBuf>,
    home: PathBuf,
    /// Each folder's ignore rules, read once (None: it has none).
    rules: HashMap<PathBuf, Option<Arc<Gitignore>>>,
}

impl Walker {
    pub fn new(roots: &[PathBuf], excluded: &[PathBuf]) -> Walker {
        let home = rivet_xdg::places::home();
        // A folder inside another chosen one is already covered.
        let mut kept: Vec<PathBuf> = Vec::new();
        for r in roots {
            if !never_or_out(r, &home, excluded) && !roots.iter().any(|o| o != r && r.starts_with(o)) && !kept.contains(r) {
                kept.push(r.clone());
            }
        }
        Walker { roots: kept, excluded: excluded.to_vec(), home, rules: HashMap::new() }
    }

    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }

    /// Forget the ignore rules read so far (one of their files changed).
    pub fn forget_rules(&mut self) {
        self.rules.clear();
    }

    fn rules_of(&mut self, dir: &Path) -> Option<Arc<Gitignore>> {
        if let Some(r) = self.rules.get(dir) {
            return r.clone();
        }
        let mut b = GitignoreBuilder::new(dir);
        let mut any = false;
        for name in IGNORE_FILES {
            let f = dir.join(name);
            if f.is_file() {
                any |= b.add(f).is_none();
            }
        }
        let made = if any { b.build().ok().map(Arc::new) } else { None };
        self.rules.insert(dir.to_path_buf(), made.clone());
        made
    }

    /// The rules that apply inside `dir`: its own and those of the folders above it, up to
    /// the chosen folder it is under. None when it isn't under one.
    fn chain(&mut self, dir: &Path) -> Option<Vec<Arc<Gitignore>>> {
        let root = self.roots.iter().find(|r| dir.starts_with(r))?.clone();
        let mut dirs: Vec<&Path> = dir.ancestors().take_while(|a| a.starts_with(&root)).collect();
        dirs.reverse();
        Some(dirs.into_iter().filter_map(|d| self.rules_of(d)).collect())
    }

    /// Whether a folder is still one to index: under a chosen folder, and neither it nor a
    /// folder above it left out.
    pub fn wanted_dir(&mut self, dir: &Path) -> bool {
        let Some(root) = self.roots.iter().find(|r| dir.starts_with(r)).cloned() else { return false };
        if never_or_out(dir, &self.home, &self.excluded) {
            return false;
        }
        // Each folder from the chosen one down, by the rules above it.
        let mut steps: Vec<&Path> = dir.ancestors().take_while(|a| *a != root).collect();
        steps.reverse();
        for step in steps {
            if step.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')) {
                return false;
            }
            let chain = step.parent().and_then(|p| self.chain(p)).unwrap_or_default();
            if ignored(&chain, step, true) {
                return false;
            }
        }
        true
    }

    /// What's directly in `dir` that's indexed: its files, and its folders to go into.
    pub fn list(&mut self, dir: &Path) -> (Vec<Found>, Vec<PathBuf>) {
        let (mut files, mut dirs) = (Vec::new(), Vec::new());
        let Some(chain) = self.chain(dir) else { return (files, dirs) };
        let Ok(rd) = std::fs::read_dir(dir) else { return (files, dirs) };
        for e in rd.flatten() {
            let name = e.file_name();
            let name = name.to_string_lossy();
            let Ok(kind) = e.file_type() else { continue };
            if name.starts_with('.') || kind.is_symlink() {
                continue;
            }
            let path = e.path();
            if kind.is_dir() {
                if !never_or_out(&path, &self.home, &self.excluded) && !ignored(&chain, &path, true) {
                    dirs.push(path);
                }
            } else if kind.is_file() && !crate::secret_name(&name) && !ignored(&chain, &path, false) && path.to_str().is_some() {
                let Ok(m) = e.metadata() else { continue };
                files.push((path, mtime(&m), m.len()));
            }
        }
        (files, dirs)
    }

    /// Everything indexed under `dir`: each folder is told to `dir_seen` as it is entered,
    /// each file to `file_seen`.
    pub fn tree(&mut self, dir: &Path, dir_seen: &mut dyn FnMut(&Path), file_seen: &mut dyn FnMut(Found)) {
        let mut stack = vec![dir.to_path_buf()];
        while let Some(d) = stack.pop() {
            dir_seen(&d);
            let (files, dirs) = self.list(&d);
            files.into_iter().for_each(&mut *file_seen);
            stack.extend(dirs);
        }
    }
}

fn never_or_out(path: &Path, home: &Path, excluded: &[PathBuf]) -> bool {
    crate::never(path, home) || excluded.iter().any(|x| path.starts_with(x))
}

/// The nearest rule decides, as in git: a folder's own file before the ones above it.
fn ignored(chain: &[Arc<Gitignore>], path: &Path, is_dir: bool) -> bool {
    for g in chain.iter().rev() {
        match g.matched(path, is_dir) {
            ignore::Match::Ignore(_) => return true,
            ignore::Match::Whitelist(_) => return false,
            ignore::Match::None => {}
        }
    }
    false
}

pub fn mtime(m: &std::fs::Metadata) -> i64 {
    use std::os::unix::fs::MetadataExt;
    m.mtime()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_out_hidden_ignored_excluded_and_secret() {
        let root = std::env::temp_dir().join(format!("rivet-search-walk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let put = |p: &str| {
            let f = root.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, "x").unwrap();
        };
        for p in ["a.txt", ".hidden.txt", ".git/config", "proj/src/main.rs", "proj/target/debug/out.txt", "proj/notes.log", "proj/keep.log", "proj/sub/deep/x.tmp", "proj/sub/deep/y.md", "out/old.txt", "backup/.ssh/id_rsa", "keys/server.pem", "keys/readme.md", "node_modules/pkg/index.js"] {
            put(p);
        }
        std::fs::write(root.join("proj/.gitignore"), "target/\n*.log\n!keep.log\n").unwrap();
        std::fs::write(root.join("proj/sub/.gitignore"), "*.tmp\n").unwrap();
        std::fs::write(root.join(".ignore"), "node_modules\n").unwrap();
        std::os::unix::fs::symlink(root.join("a.txt"), root.join("link.txt")).unwrap();
        let mut w = Walker::new(&[root.clone(), root.join("proj")], &[root.join("out")]);
        assert_eq!(w.roots(), std::slice::from_ref(&root));
        let (mut files, mut dirs) = (Vec::new(), Vec::new());
        w.tree(&root.clone(), &mut |d| dirs.push(d.strip_prefix(&root).unwrap().to_string_lossy().into_owned()), &mut |f| files.push(f.0.strip_prefix(&root).unwrap().to_string_lossy().into_owned()));
        files.sort();
        dirs.sort();
        assert_eq!(files, ["a.txt", "keys/readme.md", "proj/keep.log", "proj/src/main.rs", "proj/sub/deep/y.md"]);
        assert_eq!(dirs, ["", "backup", "keys", "proj", "proj/src", "proj/sub", "proj/sub/deep"]);
        assert!(w.wanted_dir(&root.join("proj/sub/deep")));
        assert!(!w.wanted_dir(&root.join("proj/target/debug")));
        assert!(!w.wanted_dir(&root.join("out")));
        assert!(!w.wanted_dir(&root.join("node_modules/pkg")));
        assert!(!w.wanted_dir(&root.join(".git")));
        assert!(!w.wanted_dir(Path::new("/etc")));
        let _ = std::fs::remove_dir_all(&root);
    }
}
