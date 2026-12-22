//! The history tape: finished calculations, kept between runs in a plain file,
//! `~/.local/share/rivet-calc/history`, one per line with tabs between the fields, oldest first.

use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;

use crate::calc::decimal::Angle;
use crate::calc::programmer::{Base, Word};
use crate::settings::Mode;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub mode: Mode,
    pub base: Base,
    pub word: Word,
    pub angle: Angle,
    pub sum: String,
    pub answer: String,
}

impl Entry {
    fn line(&self) -> String {
        let clean = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        format!("{}\t{}\t{}\t{}\t{}\t{}", self.mode.name(), self.base.label(), self.word.bits(), self.angle.name(), clean(&self.sum), clean(&self.answer))
    }

    fn parse(line: &str) -> Option<Entry> {
        let mut f = line.split('\t');
        let e = Entry { mode: Mode::parse(f.next()?)?, base: Base::parse(f.next()?)?, word: Word::parse(f.next()?)?, angle: Angle::parse(f.next()?)?, sum: f.next()?.into(), answer: f.next()?.into() };
        Some(e)
    }
}

#[derive(Default)]
pub struct History {
    /// Oldest first.
    pub entries: Vec<Entry>,
    /// None in screenshot runs, which never touch the disk.
    path: Option<PathBuf>,
}

impl History {
    pub fn path() -> PathBuf {
        rivet_xdg::places::data_home().join("rivet-calc").join("history")
    }

    pub fn load(path: PathBuf, keep: usize) -> History {
        let mut h = History { entries: Vec::new(), path: Some(path) };
        h.read();
        h.trim(keep);
        h
    }

    pub fn sample(entries: Vec<Entry>) -> History {
        History { entries, path: None }
    }

    fn read(&mut self) {
        let Some(path) = &self.path else { return };
        match std::fs::read(path) {
            Ok(bytes) => self.entries = String::from_utf8_lossy(&bytes).lines().filter_map(Entry::parse).collect(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => self.entries.clear(),
            Err(e) => eprintln!("rivet-calc: couldn't read the history: {e}"),
        }
    }

    fn trim(&mut self, keep: usize) {
        let extra = self.entries.len().saturating_sub(keep);
        self.entries.drain(..extra);
    }

    /// Adds a calculation. The file is read again first, so two windows don't undo each other.
    pub fn add(&mut self, entry: Entry, keep: usize) {
        self.read();
        if keep > 0 && self.entries.last() != Some(&entry) {
            self.entries.push(entry);
        }
        self.trim(keep);
        self.write();
    }

    pub fn remove(&mut self, entry: &Entry) {
        self.read();
        if let Some(i) = self.entries.iter().rposition(|e| e == entry) {
            self.entries.remove(i);
        }
        self.write();
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.write();
    }

    /// Drops the oldest calculations past `keep`.
    pub fn keep(&mut self, keep: usize) {
        self.read();
        self.trim(keep);
        self.write();
    }

    /// Written beside itself and renamed, readable by its owner alone.
    fn write(&self) {
        let Some(path) = &self.path else { return };
        let save = || -> std::io::Result<()> {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            let new = path.with_extension(format!("new-{}", std::process::id()));
            let mut file = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&new)?;
            for e in &self.entries {
                writeln!(file, "{}", e.line())?;
            }
            drop(file);
            std::fs::rename(&new, path)
        };
        if let Err(e) = save() {
            eprintln!("rivet-calc: couldn't save the history: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(sum: &str) -> Entry {
        Entry { mode: Mode::Standard, base: Base::Dec, word: Word::W64, angle: Angle::Degrees, sum: sum.into(), answer: "4".into() }
    }

    #[test]
    fn a_damaged_file_keeps_what_still_reads() {
        let dir = std::env::temp_dir().join(format!("rivet-calc-damaged-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("history");
        let good = entry("6*7").line();
        let mut bytes = b"garbage\n\xff\xfe\x00 not a line\nstandard\tDEC\t64\tdeg\n".to_vec();
        bytes.extend(format!("{good}\nprogrammer\tQUAD\t64\tdeg\t1\t1\n{good}\textra\n").as_bytes());
        std::fs::write(&path, bytes).unwrap();
        let mut h = History::load(path.clone(), 10);
        assert_eq!(h.entries.iter().map(|e| e.sum.as_str()).collect::<Vec<_>>(), ["6*7", "6*7"]);
        // The next calculation writes the file again, clean.
        h.add(entry("1+1"), 10);
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.lines().count(), 3);
        assert!(!dir.read_dir().unwrap().any(|f| f.unwrap().file_name().to_string_lossy().contains("new-")), "no half-written file is left");
        // Kept at the length chosen, oldest first out, also when the length is cut later.
        for i in 0..20 {
            h.add(entry(&format!("{i}+1")), 5);
        }
        assert_eq!(History::load(path.clone(), 100).entries.len(), 5);
        h.keep(2);
        assert_eq!(History::load(path, 100).entries.iter().map(|e| e.sum.as_str()).collect::<Vec<_>>(), ["18+1", "19+1"]);
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn kept_between_runs_and_cut_to_length() {
        let dir = std::env::temp_dir().join(format!("rivet-calc-history-{}", std::process::id()));
        let path = dir.join("history");
        let mut h = History::load(path.clone(), 2);
        assert!(h.entries.is_empty());
        for sum in ["2+2", "1+3", "1+3", "8\t/2"] {
            h.add(entry(sum), 2);
        }
        let again = History::load(path.clone(), 2);
        assert_eq!(again.entries.iter().map(|e| e.sum.as_str()).collect::<Vec<_>>(), ["1+3", "8 /2"]);
        h.remove(&again.entries[0].clone());
        assert_eq!(History::load(path.clone(), 9).entries.len(), 1);
        h.clear();
        assert!(History::load(path, 9).entries.is_empty());
        std::fs::remove_dir_all(dir).ok();
    }
}
