//! The Rivet apps' releases, from GitHub: every app is released from the one repository and told
//! apart by its tag (`v0.7.0` for Rivet Files, `rivet-notes-v0.2.0`, `softcore-v0.2.0`…). The
//! list is fetched with
//! `curl` (no TLS stack in this program) and kept in the cache folder, so the window and the
//! tray share one answer and the window has something to show before the network does.

use std::cmp::Ordering;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::SystemTime;

use rivet_i18n::t;
use serde_json::Value;

/// Where the apps are released.
pub const REPO: &str = "rivetsoft/apps";

/// The repository to look in (`RIVET_WELCOME_REPO=owner/name` for testing a fork).
pub fn repo() -> String {
    std::env::var("RIVET_WELCOME_REPO")
        .ok()
        .filter(|r| r.contains('/'))
        .unwrap_or_else(|| REPO.to_string())
}

/// A version number: numbers separated by dots, and an optional pre-release suffix
/// (`0.2.0-beta.1`), which comes before the plain number.
#[derive(Clone, Debug, Default)]
pub struct Version {
    pub nums: Vec<u64>,
    pub pre: Option<String>,
}

impl Version {
    /// `0.7.0`, `v0.7.0`, `0.2.0-beta.1`. None for anything else.
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.trim().trim_start_matches('v');
        // Build metadata (`+abc`) doesn't change which version it is.
        let s = s.split_once('+').map_or(s, |(v, _)| v);
        let (main, pre) = match s.split_once('-') {
            Some((_, "")) => return None,
            Some((m, p)) => (m, Some(p.to_string())),
            None => (s, None),
        };
        if main.is_empty() {
            return None;
        }
        let nums = main
            .split('.')
            .map(|n| n.parse::<u64>().ok())
            .collect::<Option<Vec<_>>>()?;
        Some(Version { nums, pre })
    }

    /// An edge build's day and commit, from `0.4.1-edge.20261127.gabc1234` (the nightly build
    /// of main that utilities/lib/edge.sh makes): `("2026-11-27", "abc1234")`.
    pub fn edge(&self) -> Option<(String, &str)> {
        let (day, commit) = self
            .pre
            .as_deref()?
            .strip_prefix("edge.")?
            .split_once('.')?;
        let commit = commit.strip_prefix('g').filter(|c| !c.is_empty())?;
        (day.len() == 8 && day.bytes().all(|b| b.is_ascii_digit()))
            .then(|| format!("{}-{}-{}", &day[..4], &day[4..6], &day[6..]))
            .map(|d| (d, commit))
    }

    /// As a person reads it: `0.7.0`, or `edge build abc1234 from 2026-11-27`.
    pub fn label(&self) -> String {
        match self.edge() {
            Some((day, commit)) => t!("version-edge", commit = commit, day = day),
            None => self.to_string(),
        }
    }

    /// As short as a button needs: `0.7.0`, or `edge abc1234`.
    pub fn short(&self) -> String {
        match self.edge() {
            Some((_, commit)) => format!("edge {commit}"),
            None => self.to_string(),
        }
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let main: Vec<String> = self.nums.iter().map(u64::to_string).collect();
        write!(f, "{}", main.join("."))?;
        if let Some(p) = &self.pre {
            write!(f, "-{p}")?;
        }
        Ok(())
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        let n = self.nums.len().max(other.nums.len());
        for i in 0..n {
            let (a, b) = (
                self.nums.get(i).copied().unwrap_or(0),
                other.nums.get(i).copied().unwrap_or(0),
            );
            if a != b {
                return a.cmp(&b);
            }
        }
        match (&self.pre, &other.pre) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (Some(a), Some(b)) => pre_cmp(a, b),
        }
    }
}

/// Pre-release suffixes compare part by part, as semver does: `beta.10` after `beta.2`, and a
/// number before a word (`1` before `alpha`).
fn pre_cmp(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.split('.'), b.split('.'));
    loop {
        match (x.next(), y.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(p), Some(q)) => {
                let o = match (p.parse::<u64>(), q.parse::<u64>()) {
                    (Ok(m), Ok(n)) => m.cmp(&n),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => p.cmp(q),
                };
                if o != Ordering::Equal {
                    return o;
                }
            }
        }
    }
}

/// 1.0 and 1.0.0 are the same version.
impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Version {}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub tag: String,
    /// "Rivet Notes 0.2.0".
    pub name: String,
    pub prerelease: bool,
    /// ISO 8601, as GitHub gives it.
    pub published: String,
    /// The release's page.
    pub url: String,
    pub notes: String,
    pub assets: Vec<Asset>,
}

/// GitHub's releases list (a JSON array) as releases, leaving out drafts.
pub fn parse(json: &str) -> Result<Vec<Release>, String> {
    let v: Value = serde_json::from_str(json)
        .map_err(|e| t!("releases-garbled-why", error = e.to_string()))?;
    let Some(list) = v.as_array() else {
        // An error from GitHub is an object with a message (the rate limit, mostly).
        let msg = v
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or(t!("github-not-a-list"));
        return Err(t!("github-said", message = msg));
    };
    let s = |r: &Value, k: &str| {
        r.get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    Ok(list
        .iter()
        .filter(|r| !r.get("draft").and_then(Value::as_bool).unwrap_or(false))
        .map(|r| Release {
            tag: s(r, "tag_name"),
            name: s(r, "name"),
            prerelease: r
                .get("prerelease")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            published: s(r, "published_at"),
            url: s(r, "html_url"),
            notes: s(r, "body"),
            assets: r
                .get("assets")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .map(|x| Asset {
                            name: s(x, "name"),
                            url: s(x, "browser_download_url"),
                            size: x.get("size").and_then(Value::as_u64).unwrap_or(0),
                        })
                        .filter(|a| file_name(&a.name) && web_address(&a.url))
                        .collect()
                })
                .unwrap_or_default(),
        })
        .filter(|r| !r.tag.is_empty())
        .collect())
}

/// A download's name is used as a file's name in the cache folder, so it has to be one: no
/// folders in it, and not hidden. GitHub's are; a list from anywhere else is held to it too.
fn file_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 255 && !name.starts_with('.') && !name.starts_with('-') && !name.bytes().any(|b| b == b'/' || b == b'\\' || b.is_ascii_control())
}

/// A download comes from the web: never a file on this computer, or anything else curl reads.
fn web_address(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

/// What curl's `--proto-redir` is given for an address: an https one is never sent on to plain
/// http (a stand-in server in a test is http to begin with).
pub(crate) fn redirects(url: &str) -> &'static str {
    if url.starts_with("https://") { "=https" } else { "=https,http" }
}

fn cache_file() -> PathBuf {
    crate::paths::cache().join("releases.json")
}

/// GitHub's tag for the cached list: asking again with it costs nothing when nothing changed.
fn etag_file() -> PathBuf {
    cache_file().with_extension("etag")
}

/// The list fetched last time, and when.
pub fn load_cached() -> Option<(Vec<Release>, SystemTime)> {
    let p = cache_file();
    let when = std::fs::metadata(&p).and_then(|m| m.modified()).ok()?;
    let text = std::fs::read_to_string(&p).ok()?;
    Some((parse(&text).ok()?, when))
}

/// When the cached list last changed (the tray watches this for checks made in the window).
pub fn cache_stamp() -> Option<SystemTime> {
    std::fs::metadata(cache_file())
        .and_then(|m| m.modified())
        .ok()
}

/// Where GitHub's API is (`RIVET_WELCOME_API=http://127.0.0.1:8000` points at a test server).
fn api_base() -> String {
    std::env::var("RIVET_WELCOME_API")
        .ok()
        .filter(|u| u.starts_with("http://") || u.starts_with("https://"))
        .map(|u| u.trim_end_matches('/').to_string())
        .unwrap_or_else(|| "https://api.github.com".to_string())
}

/// Pages of releases read at most, when the index can't be used: 100 a page, newest first. An
/// app with no release among the newest 500 isn't found this way, which is why the index is
/// asked first.
const MAX_PAGES: usize = 5;

/// One answer from the API.
#[derive(Debug, Default, PartialEq)]
struct Answer {
    status: u16,
    body: String,
    etag: Option<String>,
    /// The next page, from the Link header.
    next: Option<String>,
    /// `x-ratelimit-remaining` and `x-ratelimit-reset` (seconds since 1970).
    remaining: Option<u64>,
    reset: Option<u64>,
}

/// The status, headers and body curl wrote: the headers of the last response (after any
/// redirects), then the body in its own file.
fn read_answer(head: &str, body: String) -> Answer {
    let block = head
        .split("\r\n\r\n")
        .flat_map(|b| b.split("\n\n"))
        .filter(|b| b.trim_start().starts_with("HTTP/"))
        .last()
        .unwrap_or("");
    let mut a = Answer {
        body,
        ..Answer::default()
    };
    for (i, line) in block.lines().enumerate() {
        let line = line.trim_end();
        if i == 0 {
            a.status = line
                .split_whitespace()
                .nth(1)
                .and_then(|c| c.parse().ok())
                .unwrap_or(0);
            continue;
        }
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let v = v.trim();
        match k.trim().to_ascii_lowercase().as_str() {
            "etag" => a.etag = Some(v.to_string()),
            "x-ratelimit-remaining" => a.remaining = v.parse().ok(),
            "x-ratelimit-reset" => a.reset = v.parse().ok(),
            "link" => {
                a.next = v
                    .split(',')
                    .find(|l| l.contains("rel=\"next\""))
                    .and_then(|l| Some(l.split_once('<')?.1.split_once('>')?.0.to_string()))
            }
            _ => {}
        }
    }
    a
}

/// The server downloads come from, as [curl_failure] names it.
pub const DOWNLOAD_SERVER: &str = "the download server";

/// What a failed curl means for someone waiting on it. `what` is the server, as English names
/// it: "GitHub", "the catalog" and [DOWNLOAD_SERVER] are said in the person's language.
pub fn curl_failure(code: Option<i32>, stderr: &str, what: &str) -> String {
    let server = match what {
        "GitHub" => "github",
        "the catalog" => "catalog",
        DOWNLOAD_SERVER => "download",
        _ => "other",
    };
    match code {
        Some(6) => t!("curl-offline", server = server, what = what),
        Some(7) => t!("curl-refused", server = server, what = what),
        Some(28) => t!("curl-slow", server = server, what = what),
        Some(35 | 60) => t!("curl-insecure", server = server, what = what),
        _ => {
            let line = stderr
                .lines()
                .last()
                .unwrap_or("")
                .trim()
                .trim_start_matches("curl: ")
                .to_string();
            if line.is_empty() {
                t!("curl-failed", server = server, what = what)
            } else {
                t!("curl-failed-said", server = server, what = what, detail = line)
            }
        }
    }
}

/// `curl` couldn't be started at all.
pub fn no_curl(e: std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::NotFound {
        t!("no-curl", program = crate::host().title)
    } else {
        t!("no-curl-run", error = e.to_string())
    }
}

/// The header a token goes to GitHub in, for curl to read from its standard input (`-H @-`):
/// a command line can be read by every user of the computer. A token, when there is one, lifts
/// the limit from 60 checks an hour to 5000. It only ever goes to GitHub itself.
fn token_header(url: &str, token: Option<&str>) -> Option<String> {
    let t = token?.trim();
    let whole = !t.is_empty() && !t.contains(['\n', '\r']);
    (whole && url.starts_with("https://api.github.com/"))
        .then(|| format!("Authorization: Bearer {t}\n"))
}

/// Ask the API for one page. With `etag`, an unchanged list comes back as 304 and empty.
fn get(url: &str, etag: Option<&str>) -> Result<Answer, String> {
    let dir = crate::paths::cache();
    let _ = std::fs::create_dir_all(&dir);
    let body_file = dir.join(format!("answer-{}.part", std::process::id()));
    let mut cmd = Command::new("curl");
    cmd.args([
        "-sSL",
        "--proto",
        "=https,http",
        "--proto-redir",
        redirects(url),
        "--connect-timeout",
        "15",
        "--max-time",
        "30",
        "--retry",
        "2",
        "-D",
        "-",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "X-GitHub-Api-Version: 2022-11-28",
        "-A",
        &crate::agent(),
    ]);
    if let Some(t) = etag {
        cmd.arg("-H").arg(format!("If-None-Match: {t}"));
    }
    let token = ["RIVET_WELCOME_GITHUB_TOKEN", "GITHUB_TOKEN"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|t| !t.trim().is_empty()));
    let header = token_header(url, token.as_deref());
    if header.is_some() {
        cmd.args(["-H", "@-"]);
    }
    let mut child = cmd
        .arg("-o")
        .arg(&body_file)
        .arg(url)
        .stdin(if header.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(no_curl)?;
    if let (Some(h), Some(mut input)) = (header, child.stdin.take()) {
        use std::io::Write;
        let _ = input.write_all(h.as_bytes());
    }
    let out = child.wait_with_output().map_err(no_curl)?;
    let body = std::fs::read_to_string(&body_file).unwrap_or_default();
    let _ = std::fs::remove_file(&body_file);
    if !out.status.success() {
        return Err(curl_failure(
            out.status.code(),
            &String::from_utf8_lossy(&out.stderr),
            "GitHub",
        ));
    }
    Ok(read_answer(&String::from_utf8_lossy(&out.stdout), body))
}

/// Why GitHub said no, in words, with when to try again.
fn refusal(a: &Answer, now: u64, repo: &str) -> String {
    let limited = a.status == 429 || (a.status == 403 && a.remaining == Some(0));
    if !limited {
        let msg = serde_json::from_str::<Value>(&a.body)
            .ok()
            .and_then(|v| v.get("message").and_then(Value::as_str).map(String::from));
        return match (a.status, msg) {
            (404, _) => t!("github-no-releases", repo = repo),
            (s, Some(m)) => t!("github-answered-said", status = s.to_string(), message = m),
            (s, None) => t!("github-answered", status = s.to_string()),
        };
    }
    match a.reset.map(|r| r.saturating_sub(now).div_ceil(60)) {
        Some(0 | 1) => t!("github-limit-minute").into(),
        Some(m) if m < 90 => t!("github-limit-minutes", count = m),
        Some(m) => t!("github-limit-hours", count = m.div_ceil(60)),
        None => t!("github-limit-hour").into(),
    }
}

/// Every page of releases (up to `MAX_PAGES`) as one JSON array, or None when the first page
/// hasn't changed since `etag`.
fn fetch_remote(
    repo: &str,
    etag: Option<&str>,
) -> Result<Option<(String, Option<String>)>, String> {
    let mut url = format!("{}/repos/{repo}/releases?per_page=100", api_base());
    let mut all: Vec<Value> = Vec::new();
    let mut first_etag = None;
    for page in 0..MAX_PAGES {
        let a = get(&url, if page == 0 { etag } else { None })?;
        if page == 0 && a.status == 304 {
            return Ok(None);
        }
        if a.status != 200 {
            let now = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            return Err(refusal(&a, now, repo));
        }
        // Checked one page at a time, so a page that isn't a list says what GitHub said.
        parse(&a.body)?;
        match serde_json::from_str::<Value>(&a.body) {
            Ok(Value::Array(list)) => all.extend(list),
            _ => return Err(t!("releases-garbled").into()),
        }
        if page == 0 {
            first_etag = a.etag.clone();
        }
        match a.next {
            Some(n) => url = n,
            None => break,
        }
    }
    Ok(Some((Value::Array(all).to_string(), first_etag)))
}

/// Write a file so a reader never sees half of it, even with two Rivet Managers at once. Whether
/// it was written: a full disk leaves the file as it was, and nothing beside it.
fn write_whole(p: &std::path::Path, text: &str) -> bool {
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let tmp = p.with_extension(format!("part-{}", std::process::id()));
    if std::fs::write(&tmp, text).is_ok() && std::fs::rename(&tmp, p).is_ok() {
        return true;
    }
    let _ = std::fs::remove_file(&tmp);
    false
}

/// Keep a list just fetched, and GitHub's tag for it. The tag is kept only beside the list it
/// came with: left beside an older list (the disk was full), every later check would be
/// answered "nothing changed" and the new releases would never show.
fn keep(file: &std::path::Path, etag_file: &std::path::Path, json: &str, tag: Option<&str>) {
    let kept = write_whole(file, json);
    match tag.filter(|_| kept) {
        Some(t) => {
            write_whole(etag_file, t);
        }
        None => {
            let _ = std::fs::remove_file(etag_file);
        }
    }
}

/// Look for releases now (blocking: run it off the UI thread), and keep the answer. The list is
/// asked for with the last answer's tag, so a check that finds nothing new is free and quick.
/// `RIVET_WELCOME_RELEASES=FILE` reads the list from a file instead, for testing.
pub fn check() -> Result<Vec<Release>, String> {
    // The catalog is asked for with the releases, at most every few hours; the last good one,
    // or the built-in copy, is used whatever it answers.
    if !cfg!(test) {
        let _ = crate::feed::refresh(false);
    }
    if let Ok(f) = std::env::var("RIVET_WELCOME_RELEASES") {
        let json = std::fs::read_to_string(&f).map_err(|e| t!("error-read-file", path = f.as_str(), error = e.to_string()))?;
        let list = parse(&json)?;
        write_whole(&cache_file(), &json);
        return Ok(list);
    }
    check_repo(&repo())
}

/// The cached list is current as of now.
fn touch(file: &std::path::Path) {
    if let Ok(f) = std::fs::File::options().append(true).open(file) {
        let _ = f.set_modified(SystemTime::now());
    }
}

/// The repository's releases, kept in the cache: from the signed index on the catalog release
/// (`index`), and from GitHub's own list, asked for with the last answer's tag, when the index
/// can't be used.
fn check_repo(repo: &str) -> Result<Vec<Release>, String> {
    let file = cache_file();
    let etag_file = etag_file();
    let cached = std::fs::read_to_string(&file)
        .ok()
        .and_then(|t| parse(&t).ok());
    let index = crate::index::Index::here(repo);
    if let Some(i) = &index {
        match i.fetch(cached.is_some(), crate::index::now()) {
            Ok(crate::index::Got::Unchanged) => {
                touch(&file);
                return Ok(cached.unwrap_or_default());
            }
            Ok(crate::index::Got::List(json, mark)) => {
                if let Ok(list) = parse(&json) {
                    // GitHub's tag was for its own list, which this one replaces.
                    if write_whole(&file, &json) {
                        let _ = std::fs::remove_file(&etag_file);
                        i.keep(&mark);
                    } else {
                        i.forget();
                    }
                    return Ok(list);
                }
            }
            // No index to use: GitHub's list, below.
            Err(_) => {}
        }
    }
    let etag = cached
        .as_ref()
        .and_then(|_| std::fs::read_to_string(&etag_file).ok())
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty());
    match fetch_remote(repo, etag.as_deref())? {
        None => {
            // Unchanged: the cached list is current as of now.
            touch(&file);
            Ok(cached.unwrap_or_default())
        }
        Some((json, tag)) => {
            let list = parse(&json)?;
            keep(&file, &etag_file, &json, tag.as_deref());
            // The list kept is GitHub's now, so the index is asked for whole next time.
            if let Some(i) = &index {
                i.forget();
            }
            Ok(list)
        }
    }
}

/// "5 minutes ago".
pub fn ago(when: SystemTime) -> String {
    let secs = SystemTime::now()
        .duration_since(when)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    match secs {
        0..60 => t!("ago-now").into(),
        60..3600 => t!("ago-minutes", count = secs / 60),
        3600..86_400 => t!("ago-hours", count = secs / 3600),
        _ => t!("ago-days", count = secs / 86_400),
    }
}

/// A date from GitHub's time stamp: "2026-11-17".
pub fn day(published: &str) -> &str {
    published.get(..10).unwrap_or(published)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list that couldn't be kept (a full disk) leaves no tag behind: with the new tag beside
    /// the old list, GitHub would answer every later check "nothing changed".
    #[test]
    fn a_tag_is_kept_only_with_its_list() {
        let dir = std::env::temp_dir().join(format!("rivet-install-etag-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (file, etag) = (dir.join("releases.json"), dir.join("releases.etag"));
        keep(&file, &etag, "[]", Some("\"one\""));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "[]");
        assert_eq!(std::fs::read_to_string(&etag).unwrap(), "\"one\"");
        // The list can't be written: a folder is in its place.
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir_all(file.join("in the way")).unwrap();
        keep(&file, &etag, "[1]", Some("\"two\""));
        assert!(!etag.exists(), "the tag went with the list it was for");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "and nothing is left beside it");
        // GitHub gave no tag: the last one goes.
        std::fs::remove_dir_all(&file).unwrap();
        keep(&file, &etag, "[]", Some("\"one\""));
        keep(&file, &etag, "[2]", None);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "[2]");
        assert!(!etag.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A download's name becomes a file's name in the cache folder and its address goes to
    /// curl, so a list that names a path or a file on this computer loses that download.
    #[test]
    fn downloads_are_plain_file_names_from_the_web() {
        let asset = |name: &str, url: &str| serde_json::json!({ "name": name, "browser_download_url": url, "size": 10 });
        let web = "https://github.com/rivetsoft/apps/releases/download/rivet-notes-v0.4.2/x";
        let list = serde_json::json!([{ "tag_name": "rivet-notes-v0.4.2", "name": "Rivet Notes 0.4.2", "assets": [
            asset("rivet-notes-0.4.2-x86_64-linux.tar.gz", web),
            asset("rivet-notes-0.4.2-x86_64-linux.tar.gz.sha256", "http://127.0.0.1:8000/x"),
            asset("../../.config/autostart/x.desktop", web),
            asset("rivet-notes-0.4.2-/../../../.bashrc-x86_64-linux.tar.gz", web),
            asset("/etc/passwd", web),
            asset(".hidden", web),
            asset("-o", web),
            asset("", web),
            asset("a\nb", web),
            asset("passwd.tar.gz", "file:///etc/passwd"),
            asset("x.tar.gz", "ftp://example.com/x.tar.gz"),
            asset("y.tar.gz", "-K/tmp/curlrc"),
        ] }]);
        let got = parse(&list.to_string()).unwrap();
        let names: Vec<&str> = got[0].assets.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["rivet-notes-0.4.2-x86_64-linux.tar.gz", "rivet-notes-0.4.2-x86_64-linux.tar.gz.sha256"]);
        assert_eq!((redirects(web), redirects("http://127.0.0.1:8000/x")), ("=https", "=https,http"));
    }

    #[test]
    fn edge_builds_say_their_commit_and_day() {
        let v = Version::parse("0.4.1-edge.20261127.gabc1234").unwrap();
        assert_eq!(v.edge(), Some(("2026-11-27".to_string(), "abc1234")));
        assert_eq!(v.label(), "edge build abc1234 from 2026-11-27");
        assert_eq!(v.short(), "edge abc1234");
        assert!(v > Version::parse("0.4.0").unwrap() && v < Version::parse("0.4.1").unwrap());
        for s in [
            "0.4.0",
            "0.4.1-beta.1",
            "0.4.1-edge.2026.gabc",
            "0.4.1-edge.20261127.abc1234",
        ] {
            let v = Version::parse(s).unwrap();
            assert_eq!((v.edge(), v.label()), (None, s.to_string()), "{s}");
        }
    }

    #[test]
    fn versions_compare() {
        let v = |s| Version::parse(s).unwrap();
        assert!(v("0.10.0") > v("0.9.3"));
        assert!(v("v1.0") == v("1.0.0"));
        assert!(v("0.2.0") > v("0.2.0-beta.1"));
        assert!(v("0.2.0-beta.2") > v("0.2.0-beta.1"));
        assert_eq!(v("0.2.0-rc.1").to_string(), "0.2.0-rc.1");
        assert!(Version::parse("x1").is_none());
        assert!(Version::parse("").is_none());
    }

    #[test]
    fn prerelease_order() {
        let v = |s| Version::parse(s).unwrap();
        // Numbers in a suffix compare as numbers, not text.
        assert!(v("0.4.0-beta.10") > v("0.4.0-beta.2"));
        // Fewer parts come first, a number before a word, and words in order.
        assert!(v("1.0.0-alpha") < v("1.0.0-alpha.1"));
        assert!(v("1.0.0-alpha.1") < v("1.0.0-alpha.beta"));
        assert!(v("1.0.0-beta") < v("1.0.0-rc.1"));
        assert!(v("1.0.0-rc.1") < v("1.0.0"));
        assert!(v("0.3.1") < v("0.4.0-beta.1"));
        // Build metadata doesn't change the version; an empty suffix isn't one.
        assert!(v("0.4.0+abc") == v("0.4.0"));
        assert!(Version::parse("0.4.0-").is_none());
        assert!(Version::parse("0.4.x").is_none());
    }

    #[test]
    fn answers_are_read() {
        let head = "HTTP/2 302\r\nlocation: x\r\n\r\nHTTP/2 200\r\nETag: W/\"abc\"\r\nx-ratelimit-remaining: 41\r\nx-ratelimit-reset: 1795746165\r\nlink: <https://api.github.com/repositories/1/releases?per_page=100&page=2>; rel=\"next\", <https://api.github.com/repositories/1/releases?per_page=100&page=3>; rel=\"last\"\r\n\r\n";
        let a = read_answer(head, "[]".into());
        assert_eq!(a.status, 200);
        assert_eq!(a.etag.as_deref(), Some("W/\"abc\""));
        assert_eq!((a.remaining, a.reset), (Some(41), Some(1795746165)));
        assert_eq!(
            a.next.as_deref(),
            Some("https://api.github.com/repositories/1/releases?per_page=100&page=2")
        );
        let a = read_answer("HTTP/1.0 304 Not Modified\n\n", String::new());
        assert_eq!((a.status, a.next), (304, None));
    }

    #[test]
    fn refusals_say_when_to_try_again() {
        let limited = Answer {
            status: 403,
            remaining: Some(0),
            reset: Some(1_000 + 23 * 60),
            body: r#"{"message":"API rate limit exceeded for 1.2.3.4."}"#.into(),
            ..Answer::default()
        };
        assert!(refusal(&limited, 1_000, REPO).ends_with("try again in 23 minutes"));
        assert!(
            refusal(
                &Answer {
                    status: 429,
                    ..Answer::default()
                },
                0,
                REPO
            )
            .contains("in an hour")
        );
        // A 403 with checks left is some other refusal, said as GitHub said it.
        let other = Answer {
            status: 403,
            remaining: Some(30),
            body: r#"{"message":"Repository access blocked"}"#.into(),
            ..Answer::default()
        };
        assert_eq!(
            refusal(&other, 0, REPO),
            "GitHub answered 403: Repository access blocked"
        );
    }

    #[test]
    fn parses_releases() {
        let list = parse(include_str!(
            "../../../apps/rivet-manager/data/demo-releases.json"
        ))
        .unwrap();
        assert!(list.iter().any(|r| r.tag == "v0.14.1" && !r.prerelease));
        assert!(list.iter().all(|r| r.tag != "rivet-draft-v9.0.0"));
        assert!(
            parse(r#"{"message":"API rate limit exceeded"}"#)
                .unwrap_err()
                .contains("rate limit")
        );
    }

    #[test]
    fn a_token_goes_to_github_alone_and_on_one_line() {
        let api = "https://api.github.com/repos/rivetsoft/apps/releases";
        assert_eq!(
            token_header(api, Some(" sample-not-a-token\n")).as_deref(),
            Some("Authorization: Bearer sample-not-a-token\n")
        );
        assert_eq!(token_header(api, None), None);
        assert_eq!(token_header(api, Some("  ")), None);
        assert_eq!(token_header(api, Some("a\nX-Other: b")), None, "never a second header");
        for elsewhere in [
            "http://api.github.com/repos",
            "https://api.github.com.example.org/repos",
            "http://127.0.0.1:8080/repos",
        ] {
            assert_eq!(token_header(elsewhere, Some("sample-not-a-token")), None, "{elsewhere}");
        }
    }
}
