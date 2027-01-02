//! The catalog, fetched: `catalog.json` from the rolling `catalog` release of rivetsoft/apps (or
//! `RIVET_CATALOG_URL`), asked for with the last answer's ETag and date so an unchanged one costs
//! nothing, at most every few hours unless asked, and kept in `~/.cache/rivet-manager/catalog`
//! with the icons it names, each checked against its sha256. When it carries a public key, this
//! program only takes a catalog signed with it (`catalog.json.sig`, an Ed25519 signature of the
//! file's bytes). A catalog it can't use (no answer, a bad signature, a newer format, or one that
//! needs a newer Rivet Manager or rivetctl) leaves the last good one in place, and without one,
//! the built-in copy is used (catalog::current). docs/catalog.md has the whole of it.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

use base64::Engine;
use rivet_i18n::t;
use serde_json::{Value, json};

use crate::catalog::{self, Catalog, IconRef, Unusable};

/// Where the catalog is published.
pub const URL: &str = "https://github.com/rivetsoft/apps/releases/download/catalog/catalog.json";

/// The Ed25519 public keys (32 bytes, base64) a fetched catalog has to be signed with: the one
/// whose private key is the repository's RIVET_CATALOG_SIGNING_KEY. With none, a catalog would be
/// taken unsigned, and only `catalog::vet` would stand between it and the apps. docs/catalog.md
/// says how a key is made and changed.
pub const KEYS: &[&str] = &["K9vgiUwzJZ4oi3w3C8yheNDSLbktptryebhDQ8MxPAs="];

/// How long a check is good for, unless someone asks for one.
pub const EVERY_SECS: u64 = 6 * 60 * 60;

/// How long a check that failed is good for: one made offline at sign-in isn't the last word
/// for the next six hours.
pub const RETRY_SECS: u64 = 15 * 60;

/// The most a catalog or an icon may be.
const MAX_CATALOG: usize = 4 << 20;
const MAX_ICON: usize = 512 << 10;

/// What a check did.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Checked a short while ago: not asked again.
    Recent,
    /// Asked, and it hasn't changed.
    Unchanged,
    /// A new catalog is in use.
    Updated,
    /// The published catalog needs a newer version of this program (that version, when it says
    /// one), so the last one stays in use.
    NeedsClient(Option<String>),
}

/// Where the catalog in use came from, for `rivetctl doctor` and Rivet Manager's About.
#[derive(Clone, Debug, PartialEq)]
pub struct Origin {
    /// The fetched one is in use (else the built-in copy).
    pub fetched: bool,
    pub url: String,
    pub generated: Option<String>,
    pub commit: Option<String>,
    /// When it was fetched, and when it was last asked for (seconds since 1970).
    pub fetched_at: Option<u64>,
    pub checked_at: Option<u64>,
    /// It was checked against a key this program carries.
    pub signed: bool,
    /// Why the last check didn't bring a new one.
    pub error: Option<String>,
    /// A newer one is out that needs a newer version of this program.
    pub needs: Option<String>,
    pub apps: usize,
}

impl Origin {
    /// One line: "fetched from URL (made 2026-12-22T07:00:00Z, signed)" or "built in".
    pub fn summary(&self) -> String {
        let signed = if self.signed { "yes" } else { "no" };
        match (&self.generated, self.fetched) {
            (_, false) => t!("catalog-built-in", count = self.apps),
            (Some(g), true) => t!("catalog-fetched-made", url = self.url.as_str(), made = g.as_str(), signed = signed, count = self.apps),
            (None, true) => t!("catalog-fetched", url = self.url.as_str(), signed = signed, count = self.apps),
        }
    }
}

/// The last check's details, kept beside the catalog.
#[derive(Clone, Debug, Default, PartialEq)]
struct State {
    url: String,
    etag: Option<String>,
    modified: Option<String>,
    checked: u64,
    fetched: u64,
    signed: bool,
    error: Option<String>,
    needs: Option<String>,
    /// The last check failed, so the next one comes after RETRY_SECS.
    retry: bool,
}

impl State {
    fn read(dir: &Path) -> State {
        let Some(v) = std::fs::read_to_string(dir.join("state.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else {
            return State::default();
        };
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(String::from);
        let n = |k: &str| v.get(k).and_then(Value::as_u64).unwrap_or(0);
        State {
            url: s("url").unwrap_or_default(),
            etag: s("etag"),
            modified: s("modified"),
            checked: n("checked"),
            fetched: n("fetched"),
            signed: v.get("signed").and_then(Value::as_bool).unwrap_or(false),
            error: s("error"),
            needs: s("needs"),
            retry: v.get("retry").and_then(Value::as_bool).unwrap_or(false),
        }
    }

    fn write(&self, dir: &Path) {
        let v = json!({ "url": self.url, "etag": self.etag, "modified": self.modified, "checked": self.checked, "fetched": self.fetched, "signed": self.signed, "error": self.error, "needs": self.needs, "retry": self.retry });
        write_whole(&dir.join("state.json"), v.to_string().as_bytes());
    }
}

/// A file written beside its place, to be moved in. None, with nothing left there, when it
/// can't be written (a full disk).
fn stage(p: &Path, bytes: &[u8]) -> Option<PathBuf> {
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let tmp = p.with_extension(format!("part-{}", std::process::id()));
    if std::fs::write(&tmp, bytes).is_ok() {
        return Some(tmp);
    }
    let _ = std::fs::remove_file(&tmp);
    None
}

/// Move a staged file in. Whether it's there now; nothing is left beside it either way.
fn move_in(tmp: &Path, p: &Path) -> bool {
    if std::fs::rename(tmp, p).is_ok() {
        return true;
    }
    let _ = std::fs::remove_file(tmp);
    false
}

fn write_whole(p: &Path, bytes: &[u8]) -> bool {
    stage(p, bytes).is_some_and(|tmp| move_in(&tmp, p))
}

/// One answer: its status, ETag and Last-Modified (from the last response, after redirects),
/// and its body.
pub(crate) struct Answer {
    pub(crate) status: u16,
    pub(crate) etag: Option<String>,
    pub(crate) modified: Option<String>,
    pub(crate) body: Vec<u8>,
}

pub(crate) fn get(url: &str, cond: Option<(&Option<String>, &Option<String>)>, max: usize, dir: &Path) -> Result<Answer, String> {
    let _ = std::fs::create_dir_all(dir);
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let id = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (head, body) = (dir.join(format!("head-{}-{id}.part", std::process::id())), dir.join(format!("body-{}-{id}.part", std::process::id())));
    let mut cmd = Command::new("curl");
    cmd.args(["-sSL", "--proto", "=https,http", "--proto-redir", crate::releases::redirects(url), "--connect-timeout", "15", "--max-time", "30", "--max-filesize"]).arg(max.to_string()).arg("-A").arg(crate::agent()).arg("-D").arg(&head).arg("-o").arg(&body);
    if let Some((etag, modified)) = cond {
        if let Some(t) = etag {
            cmd.arg("-H").arg(format!("If-None-Match: {t}"));
        }
        if let Some(m) = modified {
            cmd.arg("-H").arg(format!("If-Modified-Since: {m}"));
        }
    }
    let out = cmd.arg(url).stdin(Stdio::null()).output().map_err(crate::releases::no_curl);
    let head_text = std::fs::read_to_string(&head).unwrap_or_default();
    let bytes = std::fs::read(&body).unwrap_or_default();
    let _ = std::fs::remove_file(&head);
    let _ = std::fs::remove_file(&body);
    let out = out?;
    if !out.status.success() {
        if out.status.code() == Some(63) {
            return Err(t!("catalog-too-big").into());
        }
        return Err(crate::releases::curl_failure(out.status.code(), &String::from_utf8_lossy(&out.stderr), "the catalog"));
    }
    let block = head_text.split("\r\n\r\n").flat_map(|b| b.split("\n\n")).filter(|b| b.trim_start().starts_with("HTTP/")).last().unwrap_or("");
    let mut a = Answer { status: 0, etag: None, modified: None, body: bytes };
    for (i, line) in block.lines().enumerate() {
        let line = line.trim_end();
        if i == 0 {
            a.status = line.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or(0);
        } else if let Some((k, v)) = line.split_once(':') {
            match k.trim().to_ascii_lowercase().as_str() {
                "etag" => a.etag = Some(v.trim().to_string()),
                "last-modified" => a.modified = Some(v.trim().to_string()),
                _ => {}
            }
        }
    }
    if a.body.len() > max {
        return Err(t!("catalog-too-big").into());
    }
    Ok(a)
}

fn sha256_hex(bytes: &[u8]) -> String {
    ring::digest::digest(&ring::digest::SHA256, bytes).as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

fn hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Whether `sig` (base64, as catalog.json.sig holds it) is one of `keys`' signatures of `msg`.
pub fn signed_by(msg: &[u8], sig: &str, keys: &[[u8; 32]]) -> bool {
    let Ok(sig) = base64::engine::general_purpose::STANDARD.decode(sig.trim()) else { return false };
    sig.len() == 64 && keys.iter().any(|k| ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, k).verify(msg, &sig).is_ok())
}

/// A key as KEYS holds it.
pub fn key(b64: &str) -> Option<[u8; 32]> {
    base64::engine::general_purpose::STANDARD.decode(b64.trim()).ok()?.try_into().ok()
}

/// A catalog's `generated` as CI writes it, `2026-12-22T07:00:00Z`: such times sort as text.
fn stamp(s: &str) -> Option<&str> {
    let b = s.as_bytes();
    let shape = b.len() == 20
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            19 => *c == b'Z',
            _ => c.is_ascii_digit(),
        });
    shape.then_some(s)
}

/// Whether a catalog made at `made` is older than the one kept, made at `kept`. Only said of two
/// times CI wrote; a catalog made by hand, with another word there or none, is taken.
pub(crate) fn older(made: &str, kept: &str) -> bool {
    matches!((stamp(made), stamp(kept)), (Some(m), Some(k)) if m < k)
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// A catalog's address, its cache folder, the keys it's checked with and the program reading it.
#[derive(Clone, Debug)]
pub struct Feed {
    pub url: String,
    pub dir: PathBuf,
    pub keys: Vec<[u8; 32]>,
    /// The program's id ("manager", "rivetctl") and version, which min_client is held to.
    pub host: (String, String),
}

impl Feed {
    /// This program's: `RIVET_CATALOG_URL` or the published one, and `RIVET_CATALOG_KEY` beside
    /// the keys it carries (for a test catalog).
    pub fn here() -> Feed {
        let url = std::env::var("RIVET_CATALOG_URL").ok().filter(|u| u.starts_with("https://") || u.starts_with("http://")).unwrap_or_else(|| URL.to_string());
        let keys = KEYS.iter().map(|k| k.to_string()).chain(std::env::var("RIVET_CATALOG_KEY").ok()).filter_map(|k| key(&k)).collect();
        let h = crate::host();
        Feed { url, dir: crate::paths::cache().join("catalog"), keys, host: (h.app.to_string(), h.version.to_string()) }
    }

    /// The folder the catalog is in: its icons are beside it.
    fn base(&self) -> &str {
        self.url.rsplit_once('/').map_or(self.url.as_str(), |(b, _)| b)
    }

    fn icon_path(&self, sha: &str) -> Option<PathBuf> {
        hex64(sha).then(|| self.dir.join("icons").join(format!("{sha}.svg")))
    }

    /// An icon's text: the fetched one when it's here, else the built-in copy's.
    fn icon(&self, r: &IconRef) -> Option<Arc<str>> {
        self.icon_path(&r.sha256).and_then(|p| std::fs::read_to_string(p).ok()).map(Arc::from).or_else(|| catalog::builtin_icon(r.file()))
    }

    fn parse(&self, text: &str) -> Result<Catalog, Unusable> {
        catalog::parse(text, (&self.host.0, &self.host.1), &|r| self.icon(r))
    }

    /// The fetched catalog kept here, when it can be used.
    pub fn load(&self) -> Option<Catalog> {
        let st = State::read(&self.dir);
        if st.url != self.url || (!self.keys.is_empty() && !st.signed) {
            return None;
        }
        let text = std::fs::read_to_string(self.dir.join("catalog.json")).ok()?;
        // The signature kept beside it is checked again each time: state.json's word alone would
        // let anything written into the cache folder pass for a signed catalog.
        if !self.keys.is_empty() {
            let sig = std::fs::read_to_string(self.dir.join("catalog.json.sig")).ok()?;
            if !signed_by(text.as_bytes(), &sig, &self.keys) {
                return None;
            }
        }
        self.parse(&text).ok().filter(|c| c.needs_client.is_none())
    }

    /// Ask for the catalog (unless it was asked for less than EVERY_SECS before `now`, or
    /// `force`), and keep it when it's new and can be used.
    pub fn refresh(&self, force: bool, now: u64) -> Result<Outcome, String> {
        let mut st = State::read(&self.dir);
        let have = self.dir.join("catalog.json").is_file() && st.url == self.url;
        let every = if st.retry { RETRY_SECS } else { EVERY_SECS };
        if !force && have && now.saturating_sub(st.checked) < every {
            return Ok(Outcome::Recent);
        }
        if st.url != self.url {
            st = State { url: self.url.clone(), ..State::default() };
        }
        st.checked = now;
        st.retry = false;
        // Only when the one kept can be used: a cache that was damaged is fetched whole again,
        // rather than left as it is by a 304.
        let cond = (have && self.load().is_some()).then_some((&st.etag, &st.modified));
        let a = match get(&self.url, cond, MAX_CATALOG, &self.dir) {
            Ok(a) => a,
            Err(e) => return Err(self.failed(st, e)),
        };
        match a.status {
            304 if have => {
                st.error = None;
                st.needs = None;
                st.write(&self.dir);
                if let Some(c) = self.load() {
                    self.fetch_icons(&c);
                }
                Ok(Outcome::Unchanged)
            }
            200 => self.take(st, a),
            s => Err(self.failed(st, t!("catalog-answered", status = s.to_string()))),
        }
    }

    fn failed(&self, mut st: State, e: String) -> String {
        st.error = Some(e.clone());
        st.retry = true;
        st.write(&self.dir);
        e
    }

    /// A catalog just fetched: checked, then kept.
    fn take(&self, mut st: State, a: Answer) -> Result<Outcome, String> {
        let Ok(text) = String::from_utf8(a.body) else {
            return Err(self.failed(st, t!("catalog-not-text").into()));
        };
        let mut sig = None;
        if !self.keys.is_empty() {
            let s = match get(&format!("{}.sig", self.url), None, 1024, &self.dir) {
                Ok(s) if s.status == 200 => String::from_utf8_lossy(&s.body).into_owned(),
                Ok(s) => return Err(self.failed(st, t!("catalog-sig-unfetched", status = s.status.to_string()))),
                Err(e) => return Err(self.failed(st, e)),
            };
            if !signed_by(text.as_bytes(), &s, &self.keys) {
                return Err(self.failed(st, t!("catalog-sig-bad").into()));
            }
            sig = Some(s);
        }
        let c = match self.parse(&text) {
            Ok(c) => c,
            Err(Unusable::Newer(n)) => {
                st.needs = Some(String::new());
                st.error = Some(Unusable::Newer(n).to_string());
                st.write(&self.dir);
                return Ok(Outcome::NeedsClient(None));
            }
            Err(e) => return Err(self.failed(st, e.to_string())),
        };
        if let Some(v) = &c.needs_client {
            st.needs = Some(v.to_string());
            st.error = None;
            st.write(&self.dir);
            return Ok(Outcome::NeedsClient(Some(v.to_string())));
        }
        // An older catalog than the one kept is a replay: its signature is as good as it ever
        // was, but it could bring back a hold that was lifted, or lift one made since.
        if let Some(kept) = self.load().and_then(|k| k.generated)
            && let Some(made) = &c.generated
            && older(made, &kept)
        {
            return Err(self.failed(st, t!("catalog-older", made = made.as_str(), kept = kept.as_str())));
        }
        // Both are written beside their places before either is moved in, so a disk that fills
        // on the second leaves the last catalog with its own signature, rather than a pair that
        // doesn't match, which isn't used (load) and would bring back the built-in copy. Then the
        // signature first: a catalog is never here beside another one's for longer than the two
        // moves take.
        let (cat, sig_file) = (self.dir.join("catalog.json"), self.dir.join("catalog.json.sig"));
        let new_sig = sig.as_ref().map(|s| stage(&sig_file, s.as_bytes()));
        let new_cat = stage(&cat, text.as_bytes());
        let kept = match (new_cat, new_sig) {
            (Some(c), None) => move_in(&c, &cat),
            (Some(c), Some(Some(s))) => {
                let moved = move_in(&s, &sig_file) && move_in(&c, &cat);
                let _ = std::fs::remove_file(&c);
                moved
            }
            (c, s) => {
                for left in [c, s.flatten()].into_iter().flatten() {
                    let _ = std::fs::remove_file(left);
                }
                false
            }
        };
        if !kept {
            return Err(self.failed(st, t!("catalog-cant-keep", path = self.dir.display().to_string())));
        }
        match &sig {
            Some(_) => {}
            None => {
                let _ = std::fs::remove_file(self.dir.join("catalog.json.sig"));
            }
        }
        st.etag = a.etag;
        st.modified = a.modified;
        st.fetched = st.checked;
        st.signed = sig.is_some();
        st.error = None;
        st.needs = None;
        st.write(&self.dir);
        self.fetch_icons(&c);
        Ok(Outcome::Updated)
    }

    /// Fetches the icons a catalog names that aren't here yet, from beside the catalog only,
    /// each kept only when it matches its sha256; the ones it no longer names go. How many came
    /// and how many were refused.
    pub fn fetch_icons(&self, c: &Catalog) -> (usize, usize) {
        let base = format!("{}/", self.base());
        let (mut got, mut refused) = (0, 0);
        let mut keep = Vec::new();
        for r in c.icons.values().flatten() {
            let Some(path) = self.icon_path(&r.sha256) else {
                refused += 1;
                continue;
            };
            keep.push(path.clone());
            if path.is_file() {
                continue;
            }
            if !r.url.starts_with(&base) || r.url[base.len()..].contains('/') {
                refused += 1;
                continue;
            }
            match get(&r.url, None, MAX_ICON, &self.dir) {
                Ok(a) if a.status == 200 && sha256_hex(&a.body) == r.sha256 => {
                    write_whole(&path, &a.body);
                    got += 1;
                }
                _ => refused += 1,
            }
        }
        if let Ok(list) = std::fs::read_dir(self.dir.join("icons")) {
            for f in list.flatten().map(|f| f.path()).filter(|p| !keep.contains(p)) {
                let _ = std::fs::remove_file(f);
            }
        }
        (got, refused)
    }

    /// Where the catalog in use comes from.
    pub fn origin(&self) -> Origin {
        let st = State::read(&self.dir);
        let fetched = self.load();
        let apps = fetched.as_ref().map_or_else(|| catalog::builtin().apps.len(), |c| c.apps.len());
        Origin {
            fetched: fetched.is_some(),
            url: self.url.clone(),
            generated: fetched.as_ref().and_then(|c| c.generated.clone()),
            commit: fetched.as_ref().and_then(|c| c.commit.clone()),
            fetched_at: fetched.as_ref().map(|_| st.fetched),
            checked_at: (st.checked > 0).then_some(st.checked),
            signed: fetched.is_some() && st.signed,
            error: st.error,
            needs: st.needs,
            apps,
        }
    }
}

/// Fetching is left to tests that ask for it: a run against a stand-in GitHub or a releases file
/// never reaches the published catalog.
fn enabled() -> bool {
    std::env::var_os("RIVET_CATALOG_URL").is_some() || (std::env::var_os("RIVET_WELCOME_API").is_none() && std::env::var_os("RIVET_WELCOME_RELEASES").is_none())
}

/// Checks for a new catalog (at most every EVERY_SECS, or now when `force`), and uses it.
pub fn refresh(force: bool) -> Result<Outcome, String> {
    if !enabled() {
        return Ok(Outcome::Recent);
    }
    let out = Feed::here().refresh(force, now());
    catalog::reload();
    out
}

/// The fetched catalog kept here, when it can be used.
pub fn load() -> Option<Catalog> {
    Feed::here().load()
}

pub fn origin() -> Origin {
    Feed::here().origin()
}

/// When a newer catalog is out that this program can't read: "Update Rivet Manager to see the
/// latest apps".
pub fn update_note() -> Option<String> {
    let f = Feed::here();
    let st = State::read(&f.dir);
    st.needs.filter(|_| st.url == f.url).map(|_| t!("catalog-update-note", program = crate::host().title))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::io::{Read, Write};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A stand-in for the catalog release: files by path, each with an ETag, answering 304 to
    /// the ETag it last gave, and counting what it was asked.
    pub(crate) struct Server {
        port: u16,
        files: Arc<Mutex<HashMap<String, Vec<u8>>>>,
        asked: Arc<Mutex<Vec<(String, bool)>>>,
        hits: Arc<AtomicUsize>,
    }

    impl Server {
        pub(crate) fn start() -> Server {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let port = l.local_addr().unwrap().port();
            let files: Arc<Mutex<HashMap<String, Vec<u8>>>> = Arc::default();
            let asked: Arc<Mutex<Vec<(String, bool)>>> = Arc::default();
            let hits = Arc::new(AtomicUsize::new(0));
            let (f, a, h) = (files.clone(), asked.clone(), hits.clone());
            std::thread::spawn(move || {
                for mut s in l.incoming().flatten() {
                    h.fetch_add(1, Ordering::SeqCst);
                    let mut req = Vec::new();
                    let mut buf = [0u8; 4096];
                    while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                        match s.read(&mut buf) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => req.extend_from_slice(&buf[..n]),
                        }
                    }
                    let text = String::from_utf8_lossy(&req).into_owned();
                    let path = text.split_whitespace().nth(1).unwrap_or("/").to_string();
                    let cond = text.lines().find_map(|l| l.strip_prefix("If-None-Match: ")).map(|t| t.trim().to_string());
                    a.lock().unwrap().push((path.clone(), cond.is_some()));
                    let body = f.lock().unwrap().get(&path).cloned();
                    let resp = match body {
                        Some(b) => {
                            let etag = format!("\"{}\"", &sha256_hex(&b)[..16]);
                            if cond.as_deref() == Some(etag.as_str()) {
                                format!("HTTP/1.1 304 Not Modified\r\nETag: {etag}\r\nConnection: close\r\n\r\n").into_bytes()
                            } else {
                                let mut r = format!("HTTP/1.1 200 OK\r\nETag: {etag}\r\nLast-Modified: Tue, 22 Dec 2026 07:00:00 GMT\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", b.len()).into_bytes();
                                r.extend(b);
                                r
                            }
                        }
                        None => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
                    };
                    let _ = s.write_all(&resp);
                }
            });
            Server { port, files, asked, hits }
        }

        pub(crate) fn url(&self, path: &str) -> String {
            format!("http://127.0.0.1:{}{path}", self.port)
        }

        pub(crate) fn put(&self, path: &str, body: impl Into<Vec<u8>>) {
            self.files.lock().unwrap().insert(path.into(), body.into());
        }

        pub(crate) fn asked_for(&self, path: &str) -> Vec<bool> {
            self.asked.lock().unwrap().iter().filter(|(p, _)| p == path).map(|(_, c)| *c).collect()
        }
    }

    const SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\"/>";

    /// A catalog in the published format, with Rivet Notes, a new app (Rivet Clock) and their
    /// icons beside it, served at /c/.
    fn publish(s: &Server, schema: u64, extra: Value) -> String {
        let icon = |name: &str| {
            let body = format!("{SVG}<!-- {name} -->");
            s.put(&format!("/c/{name}"), body.clone());
            json!({ "url": s.url(&format!("/c/{name}")), "sha256": sha256_hex(body.as_bytes()) })
        };
        let mut v = json!({
            "schema": schema,
            "generated": "2026-12-22T07:00:00Z",
            "commit": "abc1234",
            "apps": [
                { "id": "notes", "title": "Rivet Notes", "blurb": "Notes, newly worded", "kind": "app", "bin": "rivet-notes", "dist": "rivet-notes", "tag_prefix": "rivet-notes-v", "held": false, "edge_while_held": false, "system": false, "os": ["linux", "freebsd"], "icons": { "retro": icon("rivet-notes.svg"), "modern": icon("rivet-notes-modern.svg") } },
                { "id": "clock", "title": "Rivet Clock", "blurb": "Clocks for every time zone you care about", "kind": "app", "bin": "rivet-clock", "dist": "rivet-clock", "tag_prefix": "rivet-clock-v", "held": false, "edge_while_held": false, "system": false, "os": ["linux"], "icons": { "retro": icon("rivet-clock.svg"), "modern": icon("rivet-clock-modern.svg") } }
            ]
        });
        if let (Some(o), Some(e)) = (v.as_object_mut(), extra.as_object()) {
            for (k, x) in e {
                o.insert(k.clone(), x.clone());
            }
        }
        let text = serde_json::to_string_pretty(&v).unwrap();
        s.put("/c/catalog.json", text.clone());
        text
    }

    fn feed(s: &Server, name: &str, version: &str) -> Feed {
        let dir = std::env::temp_dir().join(format!("rivet-install-feed-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Feed { url: s.url("/c/catalog.json"), dir, keys: Vec::new(), host: ("manager".into(), version.into()) }
    }

    pub(crate) fn signer() -> (ring::signature::Ed25519KeyPair, [u8; 32]) {
        use ring::signature::KeyPair;
        let k = ring::signature::Ed25519KeyPair::from_seed_unchecked(&[7u8; 32]).unwrap();
        let public: [u8; 32] = k.public_key().as_ref().try_into().unwrap();
        (k, public)
    }

    pub(crate) fn sign(k: &ring::signature::Ed25519KeyPair, text: &str) -> String {
        base64::engine::general_purpose::STANDARD.encode(k.sign(text.as_bytes()).as_ref())
    }

    #[test]
    fn fetched_kept_and_asked_again_with_its_etag() {
        let s = Server::start();
        publish(&s, 1, json!({}));
        let f = feed(&s, "fetch", "0.9.0");
        assert!(f.load().is_none(), "nothing kept yet");
        assert_eq!(f.refresh(false, 1000), Ok(Outcome::Updated));
        let c = f.load().expect("kept");
        assert_eq!(c.generated.as_deref(), Some("2026-12-22T07:00:00Z"));
        assert_eq!(c.apps.iter().find(|e| e.id == "notes").unwrap().blurb, "Notes, newly worded");
        assert_eq!(std::fs::read_dir(f.dir.join("icons")).unwrap().count(), 4, "each icon, by its sum");
        let clock = c.apps.iter().find(|e| e.id == "clock").unwrap();
        assert!(clock.icon.as_deref().unwrap().contains("rivet-clock.svg"));
        assert!(clock.icon_modern.as_deref().unwrap().contains("rivet-clock-modern.svg"));

        // Within a few hours: not asked again.
        let before = s.hits.load(Ordering::SeqCst);
        assert_eq!(f.refresh(false, 1000 + 60), Ok(Outcome::Recent));
        assert_eq!(s.hits.load(Ordering::SeqCst), before);
        // Later, or asked for: asked with the ETag, and a 304 keeps what's here.
        assert_eq!(f.refresh(false, 1000 + EVERY_SECS), Ok(Outcome::Unchanged));
        assert_eq!(f.refresh(true, 1000 + EVERY_SECS + 1), Ok(Outcome::Unchanged));
        assert_eq!(s.asked_for("/c/catalog.json"), [false, true, true]);
        assert_eq!(s.hits.load(Ordering::SeqCst), before + 2, "no icon asked for again");
        let st = State::read(&f.dir);
        assert_eq!(st.modified.as_deref(), Some("Tue, 22 Dec 2026 07:00:00 GMT"));

        // Changed: fetched whole.
        publish(&s, 1, json!({ "generated": "2026-12-23T07:00:00Z" }));
        assert_eq!(f.refresh(true, 1000 + EVERY_SECS + 2), Ok(Outcome::Updated));
        assert_eq!(f.load().unwrap().generated.as_deref(), Some("2026-12-23T07:00:00Z"));
        let o = f.origin();
        assert!(o.fetched && !o.signed && o.error.is_none() && o.summary().contains("unsigned"), "{o:?}");
        let _ = std::fs::remove_dir_all(&f.dir);
    }

    #[test]
    fn offline_keeps_the_last_one_then_the_built_in_copy() {
        let s = Server::start();
        publish(&s, 1, json!({}));
        let f = feed(&s, "offline", "0.9.0");
        assert_eq!(f.refresh(false, 1), Ok(Outcome::Updated));
        // An address that never answered: nothing kept, the error kept to say.
        let dead = Feed { url: "http://127.0.0.1:1/c/catalog.json".into(), dir: f.dir.join("other"), ..f.clone() };
        assert!(dead.refresh(true, 3).is_err());
        assert!(dead.load().is_none(), "nothing fetched from there");
        assert!(dead.origin().error.is_some() && !dead.origin().fetched);
        // The same address, offline: a 404 or no answer leaves the kept one.
        s.files.lock().unwrap().clear();
        assert!(f.refresh(true, 4).is_err());
        assert!(f.load().is_some(), "the last good one stays");
        // A check that failed is tried again in minutes, not hours, and only then.
        let before = s.hits.load(Ordering::SeqCst);
        assert_eq!(f.refresh(false, 4 + 60), Ok(Outcome::Recent));
        assert_eq!(s.hits.load(Ordering::SeqCst), before);
        assert!(f.refresh(false, 4 + RETRY_SECS).is_err(), "asked again, and still not there");
        publish(&s, 1, json!({}));
        assert_eq!(f.refresh(false, 4 + 2 * RETRY_SECS), Ok(Outcome::Unchanged));
        assert_eq!(f.refresh(false, 4 + 3 * RETRY_SECS), Ok(Outcome::Recent), "one that worked is good for hours again");
        // With none kept, the built-in copy is what's used.
        let v = catalog::vet(dead.load().unwrap_or_else(|| (*catalog::builtin()).clone()), &catalog::builtin());
        assert_eq!(v.apps.len(), catalog::builtin().apps.len());
        let _ = std::fs::remove_dir_all(&f.dir);
    }

    #[test]
    fn a_bad_signature_or_sum_is_refused() {
        let s = Server::start();
        let (k, public) = signer();
        let text = publish(&s, 1, json!({}));
        let mut f = feed(&s, "signed", "0.9.0");
        f.keys = vec![public];
        // No signature at all.
        assert!(f.refresh(true, 1).unwrap_err().contains("signature"));
        assert!(f.load().is_none());
        // Another key's signature.
        let other = ring::signature::Ed25519KeyPair::from_seed_unchecked(&[9u8; 32]).unwrap();
        s.put("/c/catalog.json.sig", sign(&other, &text));
        assert!(f.refresh(true, 2).unwrap_err().contains("didn't check out"));
        assert!(f.load().is_none());
        // Signed, but the file changed after.
        s.put("/c/catalog.json.sig", sign(&k, &text));
        s.put("/c/catalog.json", text.replace("Notes, newly worded", "Install this instead"));
        assert!(f.refresh(true, 3).is_err());
        assert!(f.load().is_none());
        // Signed right: taken.
        s.put("/c/catalog.json", text.clone());
        assert_eq!(f.refresh(true, 4), Ok(Outcome::Updated));
        assert!(f.load().is_some() && f.origin().signed);
        // A cache kept from before this program carried a key isn't used.
        let unkeyed = Feed { keys: Vec::new(), ..f.clone() };
        let mut st = State::read(&f.dir);
        st.signed = false;
        st.write(&f.dir);
        assert!(unkeyed.load().is_some() && f.load().is_none());

        // An icon that isn't what its sum says is never kept, nor one from elsewhere.
        let g = feed(&s, "sums", "0.9.0");
        s.put("/c/rivet-clock.svg", "<svg>something else</svg>");
        let mut c = catalog::parse(&text, ("manager", "0.9.0"), &|_| None).unwrap();
        c.icons.get_mut("notes").unwrap()[0].url = "https://example.com/rivet-notes.svg".into();
        let (got, refused) = g.fetch_icons(&c);
        assert_eq!((got, refused), (2, 2));
        let clock = c.icons["clock"][0].sha256.clone();
        assert!(!g.dir.join("icons").join(format!("{clock}.svg")).exists());
        let _ = std::fs::remove_dir_all(&f.dir);
        let _ = std::fs::remove_dir_all(&g.dir);
    }

    /// A catalog signed long ago is still signed: served again in place of a newer one, it
    /// would undo whatever changed since (an app held back, say).
    #[test]
    fn an_older_catalog_never_replaces_a_newer_one() {
        let s = Server::start();
        let (k, public) = signer();
        let mut f = feed(&s, "replay", "0.9.0");
        f.keys = vec![public];
        let put = |extra: Value| {
            let text = publish(&s, 1, extra);
            s.put("/c/catalog.json.sig", sign(&k, &text));
            text
        };
        let old = put(json!({ "generated": "2026-12-20T07:00:00Z" }));
        put(json!({ "generated": "2026-12-23T07:00:00Z" }));
        assert_eq!(f.refresh(true, 1), Ok(Outcome::Updated));
        // The older one, with its own good signature.
        s.put("/c/catalog.json", old.clone());
        s.put("/c/catalog.json.sig", sign(&k, &old));
        let why = f.refresh(true, 2).unwrap_err();
        assert!(why.contains("2026-12-20T07:00:00Z") && why.contains("before the one kept"), "{why}");
        assert_eq!(f.load().unwrap().generated.as_deref(), Some("2026-12-23T07:00:00Z"), "the newer one stays");
        assert_eq!(f.origin().error.as_deref(), Some(why.as_str()));
        // The same one again, or a newer one, is taken.
        put(json!({ "generated": "2026-12-23T07:00:00Z", "commit": "def5678" }));
        assert_eq!(f.refresh(true, 3), Ok(Outcome::Updated));
        put(json!({ "generated": "2026-12-24T00:00:00Z" }));
        assert_eq!(f.refresh(true, 4), Ok(Outcome::Updated));
        assert_eq!(f.load().unwrap().generated.as_deref(), Some("2026-12-24T00:00:00Z"));
        assert!(older("2026-12-22T07:00:00Z", "2026-12-22T07:00:01Z") && !older("2026-12-22T07:00:00Z", "2026-12-22T07:00:00Z"));
        assert!(!older("later", "2026-12-22T07:00:00Z") && !older("2026-12-22T07:00:00Z", "9") && !older("2026-12-22 07:00:00Z", "2026-12-23T07:00:00Z"), "only times as CI writes them are compared");
        let _ = std::fs::remove_dir_all(&f.dir);
    }

    /// A newer catalog that can't be kept (a full disk) leaves the last one with its own
    /// signature, still in use, and nothing beside them.
    #[test]
    fn a_catalog_that_cant_be_kept_leaves_the_last_pair() {
        let s = Server::start();
        let (k, public) = signer();
        let mut f = feed(&s, "pair", "0.9.0");
        f.keys = vec![public];
        let put = |extra: Value| {
            let text = publish(&s, 1, extra);
            s.put("/c/catalog.json.sig", sign(&k, &text));
        };
        put(json!({}));
        assert_eq!(f.refresh(true, 1), Ok(Outcome::Updated));
        put(json!({ "generated": "2026-12-23T07:00:00Z" }));
        // Something in the way of the new catalog where it's written before it's moved in.
        let in_the_way = f.dir.join(format!("catalog.part-{}", std::process::id()));
        std::fs::create_dir_all(in_the_way.join("x")).unwrap();
        assert!(f.refresh(true, 2).unwrap_err().contains("couldn't keep the catalog"));
        assert_eq!(f.load().unwrap().generated.as_deref(), Some("2026-12-22T07:00:00Z"), "the last one, with its own signature");
        assert!(!f.dir.join(format!("catalog.json.part-{}", std::process::id())).exists(), "the new signature isn't left beside it");
        std::fs::remove_dir_all(&in_the_way).unwrap();
        assert_eq!(f.refresh(false, 2 + RETRY_SECS), Ok(Outcome::Updated));
        assert_eq!(f.load().unwrap().generated.as_deref(), Some("2026-12-23T07:00:00Z"));
        let _ = std::fs::remove_dir_all(&f.dir);
    }

    /// The cache folder is the person's own, so anything running as them can write in it: what's
    /// kept is used only while it still matches its signature, whatever state.json says.
    #[test]
    fn a_kept_catalog_is_checked_against_its_signature_again() {
        let s = Server::start();
        let (k, public) = signer();
        let text = publish(&s, 1, json!({}));
        s.put("/c/catalog.json.sig", sign(&k, &text));
        let mut f = feed(&s, "kept", "0.9.0");
        f.keys = vec![public];
        assert_eq!(f.refresh(true, 1), Ok(Outcome::Updated));
        assert!(f.load().is_some() && State::read(&f.dir).signed);
        // Changed where it's kept, with state.json still saying it was signed.
        let kept = f.dir.join("catalog.json");
        std::fs::write(&kept, text.replace("Notes, newly worded", "Install this instead")).unwrap();
        assert!(f.load().is_none() && !f.origin().fetched, "the built-in copy is used instead");
        // The next check fetches it whole, though the server would say it hasn't changed.
        assert_eq!(f.refresh(true, 2), Ok(Outcome::Updated));
        assert_eq!(s.asked_for("/c/catalog.json"), [false, false]);
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), text);
        // Without its signature, or with another key's, it isn't used either.
        let sig = f.dir.join("catalog.json.sig");
        let other = ring::signature::Ed25519KeyPair::from_seed_unchecked(&[9u8; 32]).unwrap();
        std::fs::write(&sig, sign(&other, &text)).unwrap();
        assert!(f.load().is_none());
        std::fs::remove_file(&sig).unwrap();
        assert!(f.load().is_none());
        let _ = std::fs::remove_dir_all(&f.dir);
    }

    #[test]
    fn a_newer_format_or_client_keeps_the_last_one() {
        let s = Server::start();
        publish(&s, 1, json!({}));
        let f = feed(&s, "newer", "0.9.0");
        assert_eq!(f.refresh(true, 1), Ok(Outcome::Updated));
        // A format this program doesn't read.
        publish(&s, 2, json!({ "generated": "later" }));
        assert_eq!(f.refresh(true, 2), Ok(Outcome::NeedsClient(None)));
        assert_eq!(f.load().unwrap().generated.as_deref(), Some("2026-12-22T07:00:00Z"));
        assert!(f.origin().needs.is_some());
        // One that needs a newer Rivet Manager; rivetctl's minimum is its own.
        publish(&s, 1, json!({ "generated": "later", "min_client": { "manager": "1.2.0", "rivetctl": "0.1.0" } }));
        assert_eq!(f.refresh(true, 3), Ok(Outcome::NeedsClient(Some("1.2.0".into()))));
        assert_eq!(f.load().unwrap().generated.as_deref(), Some("2026-12-22T07:00:00Z"), "the last good one");
        let ctl = Feed { host: ("rivetctl".into(), "0.5.0".into()), dir: f.dir.join("ctl"), ..f.clone() };
        assert_eq!(ctl.refresh(true, 3), Ok(Outcome::Updated));
        // Once this program is new enough, it's taken.
        let newer = Feed { host: ("manager".into(), "1.2.0".into()), ..f.clone() };
        assert_eq!(newer.refresh(true, 4), Ok(Outcome::Updated));
        assert_eq!(newer.load().unwrap().generated.as_deref(), Some("later"));
        assert!(newer.origin().needs.is_none());
        let _ = std::fs::remove_dir_all(&f.dir);
    }

    #[test]
    fn signatures_from_openssl_check_out() {
        // CI signs with `openssl pkeyutl -sign -rawin`: a plain Ed25519 signature of the file.
        let (k, public) = signer();
        let sig = sign(&k, "{}\n");
        assert!(signed_by(b"{}\n", &sig, &[public]));
        assert!(signed_by(b"{}\n", &format!("{sig}\n"), &[public]), "a newline after it is fine");
        assert!(!signed_by(b"{} \n", &sig, &[public]));
        assert!(!signed_by(b"{}\n", "not base64", &[public]));
        assert!(!signed_by(b"{}\n", &sig, &[]));
        assert_eq!(key(&base64::engine::general_purpose::STANDARD.encode(public)), Some(public));
        assert_eq!(key("dG9vIHNob3J0"), None);
        assert!(KEYS.iter().all(|k| key(k).is_some()), "every key this program carries reads");
    }
}
