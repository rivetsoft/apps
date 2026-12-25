//! The index on disk: one file of records, each a file's path, when it changed, its size and
//! its folded text with where the capitals were. A file indexed again, or gone, is a new
//! record at the end; the older one is dead weight until the file is written out again
//! without it. Only this process writes the file, it only ever grows or is replaced by a
//! rename, and a record counts once all of it is there, so a crash mid-write loses that one
//! record and nothing else.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const MAGIC: &[u8; 8] = b"RVSEARCH";
const VERSION: u32 = 1;
const HEAD: usize = 16;
/// A record's fixed part: its length, the time, the size, then the lengths of its three parts.
const FIXED: usize = 32;
const END: u8 = 0xA5;
const GONE: u8 = 1;

/// One file in the index.
#[derive(Clone, Debug)]
pub struct Doc {
    pub path: Arc<str>,
    pub mtime: i64,
    pub size: u64,
    /// Where its capitals and text are in the index file, and how long.
    at: u64,
    caps_len: u32,
    text_len: u32,
    /// The whole record's length in the file.
    record: u64,
}

pub struct Store {
    file_path: PathBuf,
    file: File,
    /// How much of the file is whole records.
    len: u64,
    map: Option<memmap2::Mmap>,
    docs: Vec<Option<Doc>>,
    by_path: HashMap<Arc<str>, u32>,
    /// Bytes of records that newer ones replaced.
    dead: u64,
}

impl Store {
    /// Open the index in `dir`, or start one. An index from another version, or one that
    /// doesn't read, is started again.
    pub fn open(dir: &Path) -> io::Result<Store> {
        std::fs::create_dir_all(dir)?;
        // What's in the index is what's in the person's documents: theirs alone to read.
        std::fs::set_permissions(dir, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
        let file_path = dir.join("index");
        if let Some(mut s) = Store::load(&file_path) {
            // A torn record at the end: write the whole ones out again rather than cut a file
            // that might be mapped.
            if s.file.metadata()?.len() != s.len {
                s.compact()?;
            }
            return Ok(s);
        }
        Store::fresh(file_path)
    }

    fn fresh(file_path: PathBuf) -> io::Result<Store> {
        let tmp = file_path.with_extension("new");
        let mut f = private(&tmp)?;
        f.write_all(MAGIC)?;
        f.write_all(&VERSION.to_le_bytes())?;
        f.write_all(&[0; 4])?;
        drop(f);
        std::fs::rename(&tmp, &file_path)?;
        let file = std::fs::OpenOptions::new().read(true).append(true).open(&file_path)?;
        Ok(Store { file_path, file, len: HEAD as u64, map: None, docs: Vec::new(), by_path: HashMap::new(), dead: 0 })
    }

    fn load(file_path: &Path) -> Option<Store> {
        let file = std::fs::OpenOptions::new().read(true).append(true).open(file_path).ok()?;
        let size = file.metadata().ok()?.len();
        if size < HEAD as u64 {
            return None;
        }
        // Safe as long as nothing cuts the file short while it's mapped: this process only
        // appends to it or replaces it by a rename.
        let map = unsafe { memmap2::Mmap::map(&file).ok()? };
        if &map[..8] != MAGIC || map[8..12] != VERSION.to_le_bytes() {
            return None;
        }
        let mut s = Store { file_path: file_path.to_path_buf(), file, len: HEAD as u64, map: None, docs: Vec::new(), by_path: HashMap::new(), dead: 0 };
        let mut at = HEAD;
        while let Some((doc, gone, next)) = record(&map, at) {
            s.note(doc, gone);
            at = next;
        }
        s.len = at as u64;
        s.map = Some(map);
        Some(s)
    }

    /// Take a record into the list: it replaces any older one for its path.
    fn note(&mut self, doc: Doc, gone: bool) {
        if let Some(&i) = self.by_path.get(&doc.path)
            && let Some(old) = self.docs[i as usize].take()
        {
            self.dead += old.record;
        }
        if gone {
            self.dead += doc.record;
            self.by_path.remove(&doc.path);
        } else {
            self.by_path.insert(doc.path.clone(), self.docs.len() as u32);
            self.docs.push(Some(doc));
        }
    }

    fn append(&mut self, path: &str, mtime: i64, size: u64, flags: u8, caps: &[u8], text: &[u8]) -> io::Result<()> {
        if path.len() > u16::MAX as usize {
            return Ok(());
        }
        let body = FIXED - 4 + path.len() + caps.len() + text.len() + 1;
        let mut b = Vec::with_capacity(body + 4);
        b.extend_from_slice(&(body as u32).to_le_bytes());
        b.extend_from_slice(&mtime.to_le_bytes());
        b.extend_from_slice(&size.to_le_bytes());
        b.extend_from_slice(&(path.len() as u16).to_le_bytes());
        b.extend_from_slice(&[flags, 0]);
        b.extend_from_slice(&(caps.len() as u32).to_le_bytes());
        b.extend_from_slice(&(text.len() as u32).to_le_bytes());
        b.extend_from_slice(path.as_bytes());
        b.extend_from_slice(caps);
        b.extend_from_slice(text);
        b.push(END);
        self.file.write_all(&b)?;
        let doc = Doc { path: path.into(), mtime, size, at: self.len + (FIXED + path.len()) as u64, caps_len: caps.len() as u32, text_len: text.len() as u32, record: b.len() as u64 };
        self.len += b.len() as u64;
        self.note(doc, flags & GONE != 0);
        Ok(())
    }

    /// Add a file, or replace what the index had for it. `text` is folded (see `fold`).
    pub fn put(&mut self, path: &str, mtime: i64, size: u64, text: &str, caps: &[u8]) -> io::Result<()> {
        self.append(path, mtime, size, 0, caps, text.as_bytes())
    }

    pub fn remove(&mut self, path: &str) -> io::Result<()> {
        if self.by_path.contains_key(path) { self.append(path, 0, 0, GONE, &[], &[]) } else { Ok(()) }
    }

    /// When the indexed file changed and its size, as they were when it was indexed.
    pub fn meta(&self, path: &str) -> Option<(i64, u64)> {
        let d = self.docs[*self.by_path.get(path)? as usize].as_ref()?;
        Some((d.mtime, d.size))
    }

    /// The indexed files a test picks: every path it says yes to.
    pub fn paths(&self, mut pick: impl FnMut(&str) -> bool) -> Vec<Arc<str>> {
        self.docs.iter().flatten().filter(|d| pick(&d.path)).map(|d| d.path.clone()).collect()
    }

    /// How long a file's text is in the index (None: the file isn't in it).
    pub fn text_len(&self, path: &str) -> Option<u32> {
        Some(self.docs[*self.by_path.get(path)? as usize].as_ref()?.text_len)
    }

    /// How many files are in it with their text.
    pub fn docs_with_text(&self) -> u64 {
        self.docs.iter().flatten().filter(|d| d.text_len > 0).count() as u64
    }

    pub fn count(&self) -> usize {
        self.by_path.len()
    }

    /// The file's size on disk.
    pub fn bytes(&self) -> u64 {
        self.len
    }

    /// The size of what's current in it.
    pub fn live(&self) -> u64 {
        self.len - self.dead
    }

    /// Write the file out again without the records newer ones replaced, once they are a
    /// quarter of it and worth the writing.
    pub fn tidy(&mut self) -> io::Result<()> {
        if self.dead > 4 * 1024 * 1024 && self.dead * 4 > self.len { self.compact() } else { Ok(()) }
    }

    fn compact(&mut self) -> io::Result<()> {
        self.remap();
        let tmp = self.file_path.with_extension("new");
        let mut out = io::BufWriter::new(private(&tmp)?);
        out.write_all(MAGIC)?;
        out.write_all(&VERSION.to_le_bytes())?;
        out.write_all(&[0; 4])?;
        let (mut docs, mut at) = (Vec::with_capacity(self.by_path.len()), HEAD as u64);
        let map = self.map.as_deref().unwrap_or(&[]);
        for d in self.docs.iter().flatten() {
            let start = (d.at - (FIXED + d.path.len()) as u64) as usize;
            let Some(bytes) = map.get(start..start + d.record as usize) else { continue };
            out.write_all(bytes)?;
            docs.push(Some(Doc { at: at + (FIXED + d.path.len()) as u64, ..d.clone() }));
            at += d.record;
        }
        out.into_inner().map_err(|e| e.into_error())?.sync_all()?;
        std::fs::rename(&tmp, &self.file_path)?;
        self.file = std::fs::OpenOptions::new().read(true).append(true).open(&self.file_path)?;
        self.by_path = docs.iter().flatten().enumerate().map(|(i, d)| (d.path.clone(), i as u32)).collect();
        self.docs = docs;
        (self.len, self.dead, self.map) = (at, 0, None);
        Ok(())
    }

    /// Start again with nothing in it.
    pub fn clear(&mut self) -> io::Result<()> {
        *self = Store::fresh(self.file_path.clone())?;
        Ok(())
    }

    /// Map what has been written since the last look, so `docs` can read it.
    pub fn remap(&mut self) {
        if self.map.as_ref().is_none_or(|m| (m.len() as u64) < self.len) {
            // See `load` for why this is safe.
            self.map = unsafe { memmap2::Mmap::map(&self.file).ok() };
        }
    }

    pub fn mapped(&self) -> bool {
        self.map.as_ref().is_some_and(|m| m.len() as u64 >= self.len)
    }

    /// Every current file with its folded text and its capitals. Call `remap` first: a file
    /// written since isn't here.
    pub fn docs(&self) -> impl Iterator<Item = (&Doc, &str, &[u8])> {
        let map = self.map.as_deref().unwrap_or(&[]);
        self.docs.iter().flatten().filter_map(move |d| {
            let caps = map.get(d.at as usize..d.at as usize + d.caps_len as usize)?;
            let text = map.get(d.at as usize + d.caps_len as usize..d.at as usize + (d.caps_len + d.text_len) as usize)?;
            Some((d, std::str::from_utf8(text).ok()?, caps))
        })
    }
}

/// A new file only its owner can read.
fn private(path: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    let _ = std::fs::remove_file(path);
    std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)
}

/// The record at `at`: the file it tells of, whether it says the file is gone, and where the
/// next one starts. None at the end, or at a record that isn't all there.
fn record(map: &[u8], at: usize) -> Option<(Doc, bool, usize)> {
    let u32_at = |i: usize| map.get(i..i + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize);
    let body = u32_at(at)?;
    let end = at.checked_add(4)?.checked_add(body)?;
    if body < FIXED - 3 || map.get(end - 1) != Some(&END) {
        return None;
    }
    let mtime = i64::from_le_bytes(map.get(at + 4..at + 12)?.try_into().ok()?);
    let size = u64::from_le_bytes(map.get(at + 12..at + 20)?.try_into().ok()?);
    let path_len = u16::from_le_bytes(map.get(at + 20..at + 22)?.try_into().ok()?) as usize;
    let flags = *map.get(at + 22)?;
    let (caps_len, text_len) = (u32_at(at + 24)?, u32_at(at + 28)?);
    if FIXED - 4 + path_len + caps_len + text_len + 1 != body {
        return None;
    }
    let path = std::str::from_utf8(map.get(at + FIXED..at + FIXED + path_len)?).ok()?;
    let doc = Doc { path: path.into(), mtime, size, at: (at + FIXED + path_len) as u64, caps_len: caps_len as u32, text_len: text_len as u32, record: (end - at) as u64 };
    Some((doc, flags & GONE != 0, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(s: &mut Store) -> Vec<(String, String)> {
        s.remap();
        let mut v: Vec<_> = s.docs().map(|(d, t, _)| (d.path.to_string(), t.to_string())).collect();
        v.sort();
        v
    }

    #[test]
    fn keeps_the_newest_of_each_file_across_a_restart() {
        let dir = std::env::temp_dir().join(format!("rivet-search-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut s = Store::open(&dir).unwrap();
        s.put("/a/one.txt", 10, 3, "one", &[]).unwrap();
        s.put("/a/two.txt", 11, 3, "two", &[0]).unwrap();
        s.put("/a/one.txt", 12, 5, "one again", &[]).unwrap();
        s.put("/a/three.txt", 13, 0, "", &[]).unwrap();
        s.remove("/a/two.txt").unwrap();
        s.remove("/a/never.txt").unwrap();
        let want = vec![("/a/one.txt".to_string(), "one again".to_string()), ("/a/three.txt".to_string(), String::new())];
        assert_eq!(texts(&mut s), want);
        assert_eq!(s.meta("/a/one.txt"), Some((12, 5)));
        let mode = |p: &Path| std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(p).unwrap().permissions()) & 0o777;
        assert_eq!((mode(&dir), mode(&dir.join("index"))), (0o700, 0o600), "only the owner reads the index");
        assert_eq!(s.meta("/a/two.txt"), None);
        assert_eq!(s.count(), 2);
        let (len, live) = (s.bytes(), s.live());
        assert!(live < len);
        drop(s);
        // A record cut short by a crash is dropped, and the rest reads.
        let mut f = std::fs::OpenOptions::new().append(true).open(dir.join("index")).unwrap();
        f.write_all(&[200, 0, 0, 0, 1, 2, 3]).unwrap();
        drop(f);
        let mut s = Store::open(&dir).unwrap();
        assert_eq!(texts(&mut s), want);
        assert_eq!(s.bytes(), live, "opening it wrote it out without the dead records");
        s.put("/a/four.txt", 1, 1, "four", &[]).unwrap();
        assert_eq!(texts(&mut s).len(), 3);
        s.clear().unwrap();
        assert_eq!((s.count(), s.bytes()), (0, HEAD as u64));
        assert!(texts(&mut s).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn another_versions_file_is_started_again() {
        let dir = std::env::temp_dir().join(format!("rivet-search-store-v-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("index"), b"RVSEARCH\x63\0\0\0\0\0\0\0 whatever").unwrap();
        let s = Store::open(&dir).unwrap();
        assert_eq!(s.count(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
