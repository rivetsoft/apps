//! The releases index: one signed file on the catalog release, `releases.json`, that lists every
//! release with downloads (utilities/lib/release_index.py makes it and catalog.yml signs it with
//! the catalog's key). The list of releases comes from it first, so a check is one request that
//! never counts against GitHub's limit and holds every app however many releases there have been.
//! GitHub's own list, read page by page, is what's left when the index can't be used: no answer,
//! a signature that doesn't check out, a newer format, an older file than the last one taken, or
//! one made days ago (it's made again each day, so that one means the job that makes it stopped).
//! docs/catalog.md has the whole of it.

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::feed;

/// Where the index is published: beside the catalog.
pub const URL: &str = "https://github.com/rivetsoft/apps/releases/download/catalog/releases.json";

/// The newest format this program reads (`index` in the file).
pub const FORMAT: u64 = 1;

/// The most an index may be.
const MAX: usize = 16 << 20;

/// How old an index may be. CI makes it again within a day whether or not the releases changed,
/// so an older one means the job stopped, and the releases since aren't in it.
const STALE_SECS: u64 = 3 * 24 * 60 * 60;

/// What's kept of the last index taken, beside the list made from it.
const STATE: &str = "releases-index.json";

/// Why an index wasn't used.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Unusable {
    /// No answer, with what curl said.
    Unreached(String),
    /// Answered with this status.
    Answered(u16),
    /// Not signed with a key this program carries.
    Unsigned,
    /// Not an index, or one with nothing in it.
    Unreadable,
    /// A format from after this program.
    Newer(u64),
    /// Made before the one taken last: its signature is as good as ever, but it would hide
    /// every release since.
    Older,
    /// Made more than STALE_SECS ago.
    Stale,
}

/// The time now, in seconds since 1970.
pub(crate) fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// A time as CI writes it, `2026-12-22T07:00:00Z`, in seconds since 1970.
fn seconds(stamp: &str) -> Option<u64> {
    let n = |from: usize, to: usize| stamp.get(from..to)?.parse::<u64>().ok();
    let marks = [(4, b'-'), (7, b'-'), (10, b'T'), (13, b':'), (16, b':'), (19, b'Z')];
    if stamp.len() != 20 || !marks.iter().all(|(at, mark)| stamp.as_bytes()[*at] == *mark) {
        return None;
    }
    let (y, m, d, h, min, s) = (n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?);
    if y < 1970 || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // A date to days since 1970 (Howard Hinnant's days_from_civil), the year starting in March.
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y / 400, y % 400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some(days * 86_400 + h * 3_600 + min * 60 + s)
}

/// The last index taken: where from, what to ask again with, and when it was made.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Mark {
    url: String,
    etag: Option<String>,
    modified: Option<String>,
    generated: Option<String>,
}

/// What asking for the index brought.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Got {
    /// The same one as last time: the list kept is current.
    Unchanged,
    /// A new one: its releases as GitHub's API lists them (`releases::parse` reads it), and
    /// the mark to keep once the list is kept.
    List(String, Mark),
}

/// An index's address, the folder its mark is kept in and the keys it's checked with.
#[derive(Clone, Debug)]
pub(crate) struct Index {
    pub(crate) url: String,
    pub(crate) dir: PathBuf,
    pub(crate) keys: Vec<[u8; 32]>,
    /// What every download's address starts with; any other is left out. None for a test's index.
    pub(crate) downloads: Option<String>,
}

impl Index {
    /// This program's index of `repo`'s releases: `RIVET_RELEASES_URL` (a test server), else
    /// the published one, checked with the catalog's keys. None for a fork's releases or a
    /// stand-in GitHub, which have no index.
    pub(crate) fn here(repo: &str) -> Option<Index> {
        let (keys, dir) = (feed::Feed::here().keys, crate::paths::cache());
        if let Some(url) = std::env::var("RIVET_RELEASES_URL").ok().filter(|u| u.starts_with("https://") || u.starts_with("http://")) {
            return Some(Index { url, dir, keys, downloads: None });
        }
        let published = repo == crate::releases::REPO && std::env::var_os("RIVET_WELCOME_API").is_none();
        published.then(|| Index { url: URL.to_string(), dir, keys, downloads: Some(format!("https://github.com/{repo}/releases/download/")) })
    }

    fn mark(&self) -> Mark {
        let Some(v) = std::fs::read_to_string(self.dir.join(STATE)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else {
            return Mark::default();
        };
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(String::from);
        let m = Mark { url: s("url").unwrap_or_default(), etag: s("etag"), modified: s("modified"), generated: s("generated") };
        if m.url == self.url { m } else { Mark::default() }
    }

    fn write(&self, m: &Mark) {
        let v = json!({ "url": m.url, "etag": m.etag, "modified": m.modified, "generated": m.generated });
        let p = self.dir.join(STATE);
        let tmp = p.with_extension(format!("part-{}", std::process::id()));
        if std::fs::write(&tmp, v.to_string()).is_err() || std::fs::rename(&tmp, &p).is_err() {
            let _ = std::fs::remove_file(&tmp);
            // Never an older mark beside a newer list.
            let _ = std::fs::remove_file(&p);
        }
    }

    /// The list from this index was kept: the next ask is with its ETag and date.
    pub(crate) fn keep(&self, m: &Mark) {
        self.write(m);
    }

    /// The list kept isn't this index's any more (GitHub's pages were read, or the list
    /// couldn't be kept): the next ask is for the whole file. When the last one was made stays,
    /// so an older one is still refused.
    pub(crate) fn forget(&self) {
        let m = self.mark();
        if m.etag.is_some() || m.modified.is_some() {
            self.write(&Mark { etag: None, modified: None, ..m });
        }
    }

    /// Ask for the index at `now`. `have` says a list is kept, so an unchanged index is worth
    /// a 304.
    pub(crate) fn fetch(&self, have: bool, now: u64) -> Result<Got, Unusable> {
        let last = self.mark();
        let cond = (have && (last.etag.is_some() || last.modified.is_some())).then_some((&last.etag, &last.modified));
        let a = feed::get(&self.url, cond, MAX, &self.dir).map_err(Unusable::Unreached)?;
        match a.status {
            // The same file as last time, which may have been left to go stale since.
            304 if cond.is_some() => {
                return if stale(last.generated.as_deref(), now) { Err(Unusable::Stale) } else { Ok(Got::Unchanged) };
            }
            200 => {}
            s => return Err(Unusable::Answered(s)),
        }
        let text = String::from_utf8(a.body).map_err(|_| Unusable::Unreadable)?;
        if !self.keys.is_empty() {
            let sig = feed::get(&format!("{}.sig", self.url), None, 1024, &self.dir).map_err(Unusable::Unreached)?;
            if sig.status != 200 || !feed::signed_by(text.as_bytes(), &String::from_utf8_lossy(&sig.body), &self.keys) {
                return Err(Unusable::Unsigned);
            }
        }
        let (list, generated) = self.read(&text, last.generated.as_deref(), now)?;
        Ok(Got::List(list, Mark { url: self.url.clone(), etag: a.etag, modified: a.modified, generated }))
    }

    /// An index's releases as GitHub's API lists them, and when it was made. `kept` is when the
    /// last one taken was made.
    fn read(&self, text: &str, kept: Option<&str>, now: u64) -> Result<(String, Option<String>), Unusable> {
        let v: Value = serde_json::from_str(text).map_err(|_| Unusable::Unreadable)?;
        match v.get("index").and_then(Value::as_u64) {
            None | Some(0) => return Err(Unusable::Unreadable),
            Some(f) if f > FORMAT => return Err(Unusable::Newer(f)),
            Some(_) => {}
        }
        let generated = v.get("generated").and_then(Value::as_str).map(String::from);
        if let (Some(made), Some(kept)) = (&generated, kept)
            && feed::older(made, kept)
        {
            return Err(Unusable::Older);
        }
        if stale(generated.as_deref(), now) {
            return Err(Unusable::Stale);
        }
        let mut list = v.get("releases").and_then(Value::as_array).filter(|l| !l.is_empty()).cloned().ok_or(Unusable::Unreadable)?;
        if let Some(from) = &self.downloads {
            for r in &mut list {
                if let Some(assets) = r.get_mut("assets").and_then(Value::as_array_mut) {
                    assets.retain(|a| a.get("browser_download_url").and_then(Value::as_str).is_some_and(|u| u.starts_with(from.as_str())));
                }
            }
        }
        let list = Value::Array(list).to_string();
        crate::releases::parse(&list).map_err(|_| Unusable::Unreadable)?;
        Ok((list, generated))
    }
}

/// Whether an index made at `generated` is too old to go by at `now`. Only said of a time CI
/// wrote: an index made by hand, with another word there or none, is taken.
fn stale(generated: Option<&str>, now: u64) -> bool {
    generated.and_then(seconds).is_some_and(|made| now.saturating_sub(made) > STALE_SECS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::tests::{Server, sign, signer};

    /// A minute after the indexes these tests publish were made.
    const NOW: u64 = 1_798_182_060;

    #[test]
    fn times_are_seconds_since_1970() {
        assert_eq!(seconds("1970-01-02T00:00:01Z"), Some(86_401));
        assert_eq!(seconds("2000-03-01T00:00:00Z"), Some(951_868_800));
        assert_eq!(seconds("2026-12-25T07:00:00Z"), Some(NOW - 60));
        for not in ["", "yesterday", "2026-12-25 07:00:00Z", "2026-13-25T07:00:00Z", "2026-12-25T07:00:00+1"] {
            assert_eq!(seconds(not), None, "{not}");
        }
        assert!(!stale(Some("2026-12-25T07:00:00Z"), NOW) && !stale(Some("by hand"), NOW) && !stale(None, NOW));
        assert!(stale(Some("2026-12-25T07:00:00Z"), NOW + STALE_SECS));
        // A clock behind the index's never makes it stale.
        assert!(!stale(Some("2026-12-25T07:00:00Z"), 0));
    }

    fn release(tag: &str, file: &str, from: &str) -> Value {
        json!({ "tag_name": tag, "name": tag, "prerelease": false, "published_at": "2026-12-25T00:00:00Z", "html_url": "https://example.com/r", "assets": [{ "name": file, "browser_download_url": format!("{from}{tag}/{file}"), "size": 10 }] })
    }

    /// Put an index on the server, signed, and its text.
    fn publish(s: &Server, format: u64, generated: &str, releases: &[Value]) -> String {
        let text = json!({ "index": format, "generated": generated, "commit": "abc1234", "releases": releases }).to_string();
        s.put("/c/releases.json", text.clone());
        s.put("/c/releases.json.sig", sign(&signer().0, &text));
        text
    }

    fn index(s: &Server, name: &str) -> Index {
        let dir = std::env::temp_dir().join(format!("rivet-install-index-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Index { url: s.url("/c/releases.json"), dir, keys: vec![signer().1], downloads: None }
    }

    fn tags(list: &str) -> Vec<String> {
        crate::releases::parse(list).unwrap().into_iter().map(|r| r.tag).collect()
    }

    #[test]
    fn taken_once_then_asked_for_with_its_etag() {
        let s = Server::start();
        let from = s.url("/dl/");
        publish(&s, 1, "2026-12-25T07:00:00Z", &[release("rivet-notes-v0.7.1", "a.tar.gz", &from), release("v0.15.0", "b.tar.gz", &from)]);
        let i = index(&s, "taken");
        let Ok(Got::List(list, mark)) = i.fetch(false, NOW) else { panic!("the index wasn't taken") };
        assert_eq!(tags(&list), ["rivet-notes-v0.7.1", "v0.15.0"]);
        assert_eq!(mark.generated.as_deref(), Some("2026-12-25T07:00:00Z"));
        // Until the list is kept, the whole file is asked for; after, with its ETag.
        assert!(matches!(i.fetch(true, NOW), Ok(Got::List(..))));
        i.keep(&mark);
        assert_eq!(i.fetch(true, NOW), Ok(Got::Unchanged));
        assert_eq!(s.asked_for("/c/releases.json"), [false, false, true]);
        // Left as it is for days, the job that makes it has stopped: unchanged or whole, it
        // isn't gone by.
        let later = NOW + STALE_SECS;
        assert_eq!(i.fetch(true, later), Err(Unusable::Stale));
        assert_eq!(i.fetch(false, later), Err(Unusable::Stale));
        // With no list kept, an unchanged index is no use: the whole file again.
        assert!(matches!(i.fetch(false, NOW), Ok(Got::List(..))));
        // A new release: a new file, taken.
        publish(&s, 1, "2026-12-26T07:00:00Z", &[release("rivet-notes-v0.7.2", "a.tar.gz", &from)]);
        let Ok(Got::List(list, _)) = i.fetch(true, NOW) else { panic!("the new index wasn't taken") };
        assert_eq!(tags(&list), ["rivet-notes-v0.7.2"]);
        // GitHub's pages were read since: the whole file is asked for, and an older one is
        // still refused.
        i.forget();
        assert!(matches!(i.fetch(true, NOW), Ok(Got::List(..))));
        assert_eq!(s.asked_for("/c/releases.json").last(), Some(&false));
        publish(&s, 1, "2026-12-24T07:00:00Z", &[release("rivet-notes-v0.7.0", "a.tar.gz", &from)]);
        assert_eq!(i.fetch(true, NOW), Err(Unusable::Older));
        let _ = std::fs::remove_dir_all(&i.dir);
    }

    #[test]
    fn one_that_cant_be_used_says_why() {
        let s = Server::start();
        let from = s.url("/dl/");
        let i = index(&s, "unusable");
        assert_eq!(i.fetch(false, NOW), Err(Unusable::Answered(404)));
        // Changed after it was signed, or signed by someone else.
        let text = publish(&s, 1, "2026-12-25T07:00:00Z", &[release("rivet-notes-v0.7.1", "a.tar.gz", &from)]);
        s.put("/c/releases.json", text.replace("0.7.1", "9.9.9"));
        assert_eq!(i.fetch(false, NOW), Err(Unusable::Unsigned));
        s.put("/c/releases.json", text.clone());
        s.put("/c/releases.json.sig", "bm90IGEgc2lnbmF0dXJl");
        assert_eq!(i.fetch(false, NOW), Err(Unusable::Unsigned));
        // The catalog, signed with the same key, isn't an index.
        let catalog = json!({ "schema": 1, "apps": [] }).to_string();
        s.put("/c/releases.json", catalog.clone());
        s.put("/c/releases.json.sig", sign(&signer().0, &catalog));
        assert_eq!(i.fetch(false, NOW), Err(Unusable::Unreadable));
        // Nothing in it, and a format from after this program.
        publish(&s, 1, "2026-12-25T07:00:00Z", &[]);
        assert_eq!(i.fetch(false, NOW), Err(Unusable::Unreadable));
        publish(&s, FORMAT + 1, "2026-12-25T07:00:00Z", &[release("rivet-notes-v0.7.1", "a.tar.gz", &from)]);
        assert_eq!(i.fetch(false, NOW), Err(Unusable::Newer(FORMAT + 1)));
        // Nobody answering.
        let gone = Index { url: "http://127.0.0.1:9/c/releases.json".into(), ..i.clone() };
        assert!(matches!(gone.fetch(false, NOW), Err(Unusable::Unreached(_))));
        let _ = std::fs::remove_dir_all(&i.dir);
    }

    /// The published index names downloads in the repository's releases only: one from anywhere
    /// else is left out, so its release has nothing to install.
    #[test]
    fn a_download_from_somewhere_else_is_left_out() {
        let s = Server::start();
        let ours = "https://github.com/rivetsoft/apps/releases/download/";
        publish(&s, 1, "2026-12-25T07:00:00Z", &[release("rivet-notes-v0.7.1", "a.tar.gz", ours), release("rivet-notes-v0.7.2", "a.tar.gz", "https://example.com/")]);
        let i = Index { downloads: Some(ours.into()), ..index(&s, "downloads") };
        let Ok(Got::List(list, _)) = i.fetch(false, NOW) else { panic!("the index wasn't taken") };
        let assets: Vec<usize> = crate::releases::parse(&list).unwrap().iter().map(|r| r.assets.len()).collect();
        assert_eq!(assets, [1, 0]);
        let _ = std::fs::remove_dir_all(&i.dir);
    }
}
