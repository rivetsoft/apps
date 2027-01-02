//! Building an app from source at a release's tag (or any branch, tag or commit) and installing
//! it as `utilities/rivet-dev install` does: the repository's own installer at that commit builds
//! it with cargo, puts the program in ~/.local/bin and adds its launcher entry, and fetches
//! anything it needs beside it (Rivet Reader's pinned PDFium). One clone is kept in the cache
//! folder and reused, with its build folder, so a build that was stopped or failed carries on
//! from the crates already compiled. What was installed is kept until the new program answers
//! with the version wanted, and put back if it doesn't. Rivet Manager, its tray and rivet-tui all
//! build through here, under the same per-app lock as a download, one build at a time.
//!
//! Which apps are built rather than downloaded is kept here too: a switch for every app in
//! Rivet Manager's settings, and each app's own answer in the `builds` file beside it.

use std::collections::HashMap;
use std::ffi::OsString;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use rivet_i18n::t;

use crate::catalog::{self, Entry, Kind};
use crate::install::{self, Stage};
use crate::releases::{Release, Version};
use crate::{local, releases};

/// Where the source is kept between builds.
pub fn source_dir() -> PathBuf {
    crate::paths::cache().join("source")
}

/// Where the last build of each app keeps its whole output, for opening after it fails.
pub fn log_path(id: &str) -> PathBuf {
    crate::paths::cache().join("logs").join(format!("{id}.log"))
}

/// How much room the source and its compiled files take, in bytes.
pub fn disk_use() -> u64 {
    fn walk(p: &Path) -> u64 {
        let Ok(m) = p.symlink_metadata() else { return 0 };
        if !m.is_dir() {
            return std::os::unix::fs::MetadataExt::blocks(&m) * 512;
        }
        std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| walk(&e.path())).sum()
    }
    walk(&source_dir())
}

/// Take away the source and everything compiled from it (installed programs stay). Refused
/// while a build has them.
pub fn clean() -> Result<(), String> {
    let _source = install::lock("source").map_err(|_| t!("build-busy").to_string())?;
    let dir = source_dir();
    match std::fs::remove_dir_all(&dir) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(t!("error-remove", path = dir.display().to_string(), error = e.to_string())),
        _ => Ok(()),
    }
}

/// Whether any app is set to build from source.
pub fn any_wanted() -> bool {
    own().values().any(|s| *s) || std::fs::read_to_string(crate::channel::settings_path()).is_ok_and(|t| every_app_in(&t))
}

/// A program a stopped installer was copying in, half there.
fn remove_half_copies(e: &Entry) {
    let head = format!(".{}.rivet-new-", e.bin);
    for f in std::fs::read_dir(local::bin_home()).into_iter().flatten().flatten() {
        if f.file_name().to_string_lossy().starts_with(&head) {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

/// The clone rivetctl 0.5 and older kept for itself, moved here once so it isn't fetched again.
fn adopt_old_source(dir: &Path) {
    let old = rivet_xdg::places::cache_home().join("rivetctl/source");
    if !dir.exists() && old.join(".git").is_dir() {
        if let Some(p) = dir.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::rename(old, dir);
    }
}

/// Each app's own answer to "build it?", one `id=source` or `id=download` to a line.
pub fn own_path() -> PathBuf {
    crate::paths::config().join("builds")
}

fn parse_own(text: &str) -> HashMap<String, bool> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .filter_map(|(k, v)| match v.trim() {
            "source" => Some((k.trim().to_string(), true)),
            "download" => Some((k.trim().to_string(), false)),
            _ => None,
        })
        .filter(|(k, _)| !k.is_empty())
        .collect()
}

/// The switch for every app, `build_from_source=true` in Rivet Manager's settings.
pub fn every_app_in(settings: &str) -> bool {
    settings.lines().filter_map(|l| l.split_once('=')).any(|(k, v)| k.trim() == "build_from_source" && v.trim() == "true")
}

/// Each app's own answer. Checks (`RIVET_WELCOME_INSTALLED`) have none, so a screenshot doesn't
/// depend on this computer.
pub fn own() -> HashMap<String, bool> {
    if std::env::var_os("RIVET_WELCOME_INSTALLED").is_some() {
        return HashMap::new();
    }
    std::fs::read_to_string(own_path()).map(|t| parse_own(&t)).unwrap_or_default()
}

/// Whether this app is built from source rather than downloaded: its own answer, else the
/// switch for every app.
pub fn wanted(id: &str) -> bool {
    if std::env::var_os("RIVET_WELCOME_INSTALLED").is_some() {
        return false;
    }
    own().get(id).copied().unwrap_or_else(|| std::fs::read_to_string(crate::channel::settings_path()).is_ok_and(|t| every_app_in(&t)))
}

/// Give an app its own answer, or (None) let it follow the switch for every app.
pub fn set_own(id: &str, source: Option<bool>) -> Result<(), String> {
    let p = own_path();
    let mut all = std::fs::read_to_string(&p).map(|t| parse_own(&t)).unwrap_or_default();
    match source {
        Some(s) => all.insert(id.to_string(), s),
        None => all.remove(id),
    };
    let mut lines: Vec<String> = all.iter().map(|(k, v)| format!("{k}={}\n", if *v { "source" } else { "download" })).collect();
    lines.sort();
    let failed = |e: std::io::Error| t!("error-write", path = p.display().to_string(), error = e.to_string());
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(failed)?;
    }
    crate::paths::write_whole(&p, lines.concat().as_bytes()).map_err(failed)
}

/// How many crates cargo compiles at once: half the processors, so a laptop stays usable and
/// runs cooler, and no more than one for each 2 GB of memory. `CARGO_BUILD_JOBS` overrides it.
pub fn jobs() -> usize {
    if let Some(n) = std::env::var("CARGO_BUILD_JOBS").ok().and_then(|v| v.parse().ok()) {
        return n;
    }
    let cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
    jobs_for(cpus, memory_kb())
}

#[cfg(not(target_os = "freebsd"))]
fn memory_kb() -> Option<u64> {
    std::fs::read_to_string("/proc/meminfo").ok().and_then(|t| t.lines().find_map(|l| l.strip_prefix("MemTotal:")?.trim().strip_suffix(" kB")?.parse::<u64>().ok()))
}

/// FreeBSD has no /proc/meminfo.
#[cfg(target_os = "freebsd")]
fn memory_kb() -> Option<u64> {
    // SAFETY: sysconf only reads a system value.
    let (pages, size) = unsafe { (libc::sysconf(libc::_SC_PHYS_PAGES), libc::sysconf(libc::_SC_PAGESIZE)) };
    (pages > 0 && size > 0).then(|| pages as u64 * (size as u64 / 1024))
}

fn jobs_for(cpus: usize, memory_kb: Option<u64>) -> usize {
    // A "2 GB" computer reports a little less than 2 GiB, so this rounds to the nearest.
    let by_memory = memory_kb.map_or(usize::MAX, |kb| ((kb as usize + (1 << 20)) / (2 << 20)).max(1));
    (cpus / 2).max(1).min(by_memory)
}

/// PATH with rustup's folder on it: a program started from the desktop often lacks it.
pub fn tool_path() -> OsString {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let cargo = std::env::var_os("CARGO_HOME").map(PathBuf::from).unwrap_or_else(|| rivet_xdg::places::home().join(".cargo")).join("bin");
    let mut dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
    if !dirs.contains(&cargo) {
        dirs.push(cargo);
    }
    std::env::join_paths(dirs).unwrap_or(path)
}

/// The oldest Rust the apps build with.
pub const RUST: &str = env!("CARGO_PKG_RUST_VERSION");

/// Whether cargo is here and at least [RUST].
pub fn rust_is_new_enough() -> bool {
    let out = Command::new("cargo").env("PATH", tool_path()).arg("--version").stdin(Stdio::null()).output();
    // "cargo 1.99.0 (3acc79c0c 2026-11-05)"
    out.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).split_whitespace().nth(1).is_some_and(|v| new_enough(v, RUST)))
}

fn new_enough(have: &str, want: &str) -> bool {
    let parts = |v: &str| {
        let mut n = v.split(['.', '-']).map(|p| p.parse::<u32>().unwrap_or(0));
        (n.next().unwrap_or(0), n.next().unwrap_or(0))
    };
    parts(have) >= parts(want)
}

/// Crates built, of how many, from cargo's progress line:
/// "Building [====>   ] 120/381: serde, libc".
pub fn crate_count(line: &str) -> Option<(u32, u32)> {
    let (_, rest) = line.trim().strip_prefix("Building [")?.split_once("] ")?;
    let (n, of) = rest.split(':').next()?.trim().split_once('/')?;
    Some((n.parse().ok()?, of.parse().ok()?))
}

/// Stops a build from another thread: the program running then, and every program it started.
#[derive(Clone, Default)]
pub struct Cancel(Arc<Stop>);

#[derive(Default)]
struct Stop {
    asked: AtomicBool,
    /// A build holds the app's lock and may have changed what's installed.
    active: AtomicBool,
    /// The process group running now.
    group: Mutex<Option<i32>>,
}

impl Cancel {
    pub fn cancel(&self) {
        self.0.asked.store(true, Ordering::SeqCst);
        if let Ok(g) = self.0.group.lock()
            && let Some(pid) = *g
        {
            // SAFETY: a signal to the process group this build started.
            unsafe { libc::kill(-pid, libc::SIGTERM) };
        }
    }

    pub fn asked(&self) -> bool {
        self.0.asked.load(Ordering::SeqCst)
    }

    /// Whether a build is under way, so stopping it has something to put back.
    pub fn active(&self) -> bool {
        self.0.active.load(Ordering::SeqCst)
    }

    fn running(&self, pid: Option<i32>) {
        if let Ok(mut g) = self.0.group.lock() {
            *g = pid;
        }
        if pid.is_some() && self.asked() {
            self.cancel();
        }
    }
}

/// Output as lines: a line ends at a newline, or at the carriage return cargo redraws its
/// progress line with.
fn lines(r: impl std::io::Read, mut each: impl FnMut(String)) {
    let mut r = std::io::BufReader::new(r);
    let mut buf = Vec::new();
    while matches!(r.read_until(b'\n', &mut buf), Ok(n) if n > 0) {
        for piece in String::from_utf8_lossy(&buf).split(['\r', '\n']) {
            let piece = piece.trim_end();
            if !piece.is_empty() {
                each(piece.to_string());
            }
        }
        buf.clear();
    }
}

/// The program, and through `KILL_GROUP` everything it starts, stops when the thread that
/// started it ends, however it ends: a window closed by force or a killed rivet-tui doesn't
/// leave cargo compiling, or an installer copying, on its own.
fn end_with_parent(cmd: &mut Command) {
    // SAFETY: prctl, procctl, getppid and raise are async-signal-safe, so fine between fork and exec.
    let parent = unsafe { libc::getpid() };
    unsafe {
        std::os::unix::process::CommandExt::pre_exec(cmd, move || {
            #[cfg(target_os = "linux")]
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM as libc::c_ulong, 0, 0, 0);
            #[cfg(target_os = "freebsd")]
            {
                let mut signal: libc::c_int = libc::SIGTERM;
                libc::procctl(libc::P_PID, 0, libc::PROC_PDEATHSIG_CTL, (&raw mut signal).cast());
            }
            // The parent ended before that took effect.
            if libc::getppid() != parent {
                libc::raise(libc::SIGTERM);
            }
            Ok(())
        });
    }
}

/// A shell that runs its arguments and, told to stop (by `Cancel`, or because the thread that
/// started it ended), stops its whole process group: cargo and the compilers it runs too.
const KILL_GROUP: &str = r#"trap 'trap - TERM INT HUP; kill 0' TERM INT HUP; "$@" & wait $!"#;

/// `cmd` in a process group of its own, which `cancel` stops, with both its streams to `log` a
/// line at a time. Whether it worked.
fn stream(cmd: &mut Command, log: &mut dyn FnMut(&str), cancel: Option<&Cancel>) -> Result<bool, String> {
    use std::os::unix::process::CommandExt;
    end_with_parent(cmd);
    let mut child = cmd.process_group(0).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|err| t!("build-start", error = err.to_string()))?;
    if let Some(c) = cancel {
        c.running(Some(child.id() as i32));
    }
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let readers: Vec<_> = [child.stdout.take().map(|o| Box::new(o) as Box<dyn std::io::Read + Send>), child.stderr.take().map(|o| Box::new(o) as _)]
        .into_iter()
        .flatten()
        .map(|r| {
            let tx = tx.clone();
            std::thread::spawn(move || lines(r, |l| drop(tx.send(l))))
        })
        .collect();
    drop(tx);
    for l in rx {
        log(&l);
    }
    for r in readers {
        let _ = r.join();
    }
    let ok = child.wait().map_err(|err| err.to_string())?.success();
    if let Some(c) = cancel {
        c.running(None);
    }
    Ok(ok)
}

/// What a canceled build says, after what was installed is put back.
pub fn cancelled_message() -> String {
    t!("build-cancelled").into()
}

/// Whether `program --version` runs and says it worked (rustup's cargo without a toolchain
/// runs, and fails).
fn have(program: &str) -> bool {
    Command::new(program).env("PATH", tool_path()).arg("--version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

/// `git -C DIR ARGS`, its output, or what went wrong.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git").arg("-C").arg(dir).args(args).stdin(Stdio::null()).output().map_err(|e| format!("couldn't run git: {e}"))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).trim().to_string());
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(err.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("git failed").trim().to_string())
}

/// "fetch@main" → ("fetch", "main"); no ref is main.
pub fn split(spec: &str) -> (&str, &str) {
    match spec.split_once('@') {
        Some((app, r)) if !r.is_empty() => (app, r),
        Some((app, _)) => (app, "main"),
        None => (spec, "main"),
    }
}

/// A branch, tag or commit as git names one: nothing git would read as an option (`--upload-pack=…`)
/// or as a remote's address.
fn plain_reference(r: &str) -> bool {
    !r.is_empty() && !r.starts_with('-') && !r.contains("..") && r.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/' | b'+'))
}

/// The clone, up to date, with `reference` checked out: its commit.
fn checkout(dir: &Path, reference: &str, log: &mut dyn FnMut(&str), cancel: Option<&Cancel>) -> Result<String, String> {
    if !plain_reference(reference) {
        return Err(t!("build-no-ref", reference = reference, repo = releases::repo()));
    }
    adopt_old_source(dir);
    if !dir.join(".git").is_dir() {
        let url = format!("https://github.com/{}.git", releases::repo());
        log(&format!("Getting the source from {url}…"));
        if let Some(p) = dir.parent() {
            std::fs::create_dir_all(p).map_err(|e| format!("couldn't make {}: {e}", p.display()))?;
        }
        let mut clone = Command::new("git");
        clone.args(["clone", "--quiet", "--filter=blob:none", "--no-checkout", &url]).arg(dir);
        let ok = match cancel {
            Some(_) => stream(&mut clone, log, cancel)?,
            None => clone.stdin(Stdio::null()).status().map_err(|e| format!("couldn't run git: {e}"))?.success(),
        };
        if !ok {
            let _ = std::fs::remove_dir_all(dir);
            return Err(if cancel.is_some_and(Cancel::asked) { cancelled_message() } else { t!("build-no-source", url = url.as_str()) });
        }
    } else {
        log("Getting the newest source…");
    }
    let mut fetch = Command::new("git");
    fetch.arg("-C").arg(dir).args(["fetch", "--quiet", "--prune", "--force", "--tags", "origin", "+refs/heads/*:refs/remotes/origin/*"]);
    if !stream(&mut fetch, log, cancel)? {
        return Err(if cancel.is_some_and(Cancel::asked) { cancelled_message() } else { t!("build-no-source", url = releases::repo()) });
    }
    let resolve = |r: &str| git(dir, &["rev-parse", "--verify", "--quiet", &format!("{r}^{{commit}}")]).ok();
    let commit = resolve(&format!("origin/{reference}"))
        .or_else(|| resolve(&format!("refs/tags/{reference}")))
        .or_else(|| resolve(reference))
        .or_else(|| {
            // A commit no branch has any more: ask for it by name.
            git(dir, &["fetch", "--quiet", "origin", reference]).ok()?;
            resolve("FETCH_HEAD")
        })
        .ok_or_else(|| t!("build-no-ref", reference = reference, repo = releases::repo()))?;
    git(dir, &["checkout", "--quiet", "--force", "--detach", &commit])?;
    Ok(commit)
}

/// Build `e` at `reference` and install it. Its output goes to `log` line by line when given,
/// else straight to this terminal. `cancel` stops it, and what was installed is put back. The
/// program's version and the commit when it worked.
pub fn build(e: &Entry, reference: &str, log: Option<&mut dyn FnMut(&str)>, cancel: Option<&Cancel>) -> Result<(String, String), String> {
    let (v, commit) = run(e, &Want::Reference(reference), log, cancel)?;
    Ok((v.to_string(), commit))
}

/// Build the release `r` of `e` from its tag (an edge build from its commit) and install it,
/// picked from a list that saw `saw` installed, as [`install::update`] does for a download.
/// `set` hears each stage and `line` each line of output, which [`log_path`] keeps too.
pub fn release(e: &Entry, r: &Release, saw: Option<&Version>, set: &dyn Fn(Stage), cancel: &Cancel, line: &mut dyn FnMut(&str)) -> Result<Version, String> {
    let version = catalog::release_version(e, r).ok_or(t!("error-not-this-apps-release"))?;
    if e.yanked.contains(&version) {
        return Err(t!("error-yanked", app = e.title.as_str(), version = version.to_string()));
    }
    let path = log_path(&e.id);
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    // Opened at the first line, so a build that's turned away (another program has this app)
    // leaves the running build's log alone.
    let mut file = None;
    set(Stage::Building { done: 0, total: 0 });
    let mut log = |l: &str| {
        if let Some(f) = file.get_or_insert_with(|| std::fs::File::create(&path).ok()) {
            let _ = writeln!(f, "{l}");
        }
        if l == WAITING {
            set(Stage::Waiting);
        } else if l.starts_with("Getting ") {
            set(Stage::Building { done: 0, total: 0 });
        } else if let Some((done, total)) = crate_count(l) {
            set(Stage::Building { done, total });
        } else if l.trim_start().starts_with("Finished ") {
            set(Stage::Installing);
        }
        line(l);
    };
    let want = Want::Release { tag: &r.tag, version, saw };
    let started = std::cell::Cell::new(false);
    let out = run(
        e,
        &want,
        Some(&mut |l: &str| {
            started.set(true);
            log(l);
        }),
        Some(cancel),
    );
    if let Err(err) = &out
        && started.get()
    {
        log(err);
    }
    out.map(|(v, _)| v)
}

/// Install or update the way the person chose: built from source when [`wanted`], else
/// downloaded.
pub fn or_download(e: &Entry, r: &Release, saw: Option<&Version>, set: &dyn Fn(Stage), cancel: &Cancel) -> Result<Version, String> {
    if wanted(&e.id) { release(e, r, saw, set, cancel, &mut |_| {}) } else { install::update(e, r, saw, set) }
}

/// [`install::start`], built from source: on a thread of its own, with `line` hearing the output.
pub fn start(e: &Entry, r: &Release, saw: Option<&Version>, cancel: Cancel, mut line: impl FnMut(&str) + Send + 'static, wake: impl Fn() + Send + 'static) -> install::Progress {
    let p: install::Progress = Arc::new(Mutex::new(Stage::Building { done: 0, total: 0 }));
    let (e, r, saw, p2) = (e.clone(), r.clone(), saw.cloned(), p.clone());
    std::thread::Builder::new()
        .name("rivet-build".into())
        .spawn(move || {
            let set = |s: Stage| {
                if let Ok(mut g) = p2.lock() {
                    *g = s;
                }
                wake();
            };
            let end = match release(&e, &r, saw.as_ref(), &set, &cancel, &mut line) {
                Ok(v) => match install::list_on_login(&e, &set) {
                    Ok(()) => Stage::Done(v),
                    Err(why) => Stage::Unlisted(v, why),
                },
                Err(_) if cancel.asked() => Stage::Cancelled,
                Err(err) => Stage::Failed(err),
            };
            set(end);
        })
        .ok();
    p
}

/// The line a build says while another one has the source.
const WAITING: &str = "Waiting for another build to finish…";

/// Ctrl+C or a closed terminal while a build is under way stops that build, so what was
/// installed is put back and cargo stops too; a second one, or one while nothing builds, ends
/// the program as usual.
pub fn cancel_on_signals(cancel: &Cancel) {
    static ASKED: AtomicBool = AtomicBool::new(false);
    extern "C" fn asked(_: libc::c_int) {
        ASKED.store(true, Ordering::SeqCst);
    }
    const SIGNALS: [libc::c_int; 3] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP];
    for signal in SIGNALS {
        // SAFETY: the handler only stores to an atomic.
        unsafe { libc::signal(signal, asked as extern "C" fn(libc::c_int) as libc::sighandler_t) };
    }
    let cancel = cancel.clone();
    std::thread::spawn(move || {
        while !ASKED.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if !cancel.active() {
            std::process::exit(130);
        }
        for signal in SIGNALS {
            // SAFETY: back to what the signal did before.
            unsafe { libc::signal(signal, libc::SIG_DFL) };
        }
        cancel.cancel();
    });
}

/// What a build is for.
enum Want<'a> {
    /// A branch, tag or commit someone named (`rivet-tui build`): the version its source says.
    Reference(&'a str),
    /// A release a list offered, which saw `saw` installed.
    Release { tag: &'a str, version: Version, saw: Option<&'a Version> },
}

fn run(e: &Entry, want: &Want, log: Option<&mut dyn FnMut(&str)>, cancel: Option<&Cancel>) -> Result<(Version, String), String> {
    if let Some(v) = &e.needs_client {
        return Err(t!("error-needs-client", app = e.title.as_str(), program = crate::host().title, version = v.to_string()));
    }
    if !have("git") {
        return Err(t!("build-needs-git").into());
    }
    if !have("cargo") {
        return Err(t!("build-needs-rust").into());
    }
    if !rust_is_new_enough() {
        return Err(t!("build-needs-newer-rust", version = RUST));
    }
    let mut quiet = |_: &str| {};
    let (log, to_terminal): (&mut dyn FnMut(&str), bool) = match log {
        Some(l) => (l, false),
        None => (&mut quiet, true),
    };
    let say = |log: &mut dyn FnMut(&str), s: &str| {
        if to_terminal {
            eprintln!("{s}");
        } else {
            log(s);
        }
    };
    let _lock = install::lock(&e.id)?;
    if let Want::Release { version, saw, .. } = want
        && let Some(v) = install::still_wanted(e, version, *saw)?
    {
        return Ok((v, String::new()));
    }
    local::name_taken(e)?;
    // One clone and one build folder for every app, so one build at a time: the rest wait.
    let mut waited = false;
    let _source = loop {
        match install::lock("source") {
            Ok(lock) => break lock,
            Err(_) if cancel.is_some_and(Cancel::asked) => return Err(cancelled_message()),
            Err(_) => {
                if !std::mem::replace(&mut waited, true) {
                    say(log, WAITING);
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        }
    };
    // Set while this build may change what's installed, for `cancel_on_signals`.
    struct Active<'a>(Option<&'a Cancel>);
    impl Drop for Active<'_> {
        fn drop(&mut self) {
            if let Some(c) = self.0 {
                c.0.active.store(false, Ordering::SeqCst);
            }
        }
    }
    if let Some(c) = cancel {
        c.0.active.store(true, Ordering::SeqCst);
    }
    let _active = Active(cancel);
    let dir = source_dir();
    // An edge build is named by its commit: its release's tag moves every night.
    let (reference, edge) = match want {
        Want::Reference(r) => (r.to_string(), None),
        Want::Release { tag, version, .. } => match version.edge() {
            Some((_, commit)) => (commit.to_string(), Some(version)),
            None => (tag.to_string(), None),
        },
    };
    let mut relay = |s: &str| say(log, s);
    let commit = checkout(&dir, &reference, &mut relay, cancel)?;
    if cancel.is_some_and(Cancel::asked) {
        return Err(cancelled_message());
    }
    let short = commit.get(..7).unwrap_or(&commit).to_string();
    let manifest = dir.join(crate::catalog::source_folder(e)).join("Cargo.toml");
    // As the nightly build does, so the program says which edge build it is.
    if let Some(v) = edge {
        stamp_version(&manifest, v).map_err(|err| t!("error-write", path = manifest.display().to_string(), error = err))?;
    }
    let want_version = match want {
        Want::Release { version, .. } => Some(version.clone()),
        Want::Reference(_) => std::fs::read_to_string(&manifest).ok().and_then(|t| t.lines().find_map(|l| l.strip_prefix("version = ")).and_then(|v| Version::parse(v.trim().trim_matches('"')))),
    };
    let backup = install::Backup::take(e, want_version.as_ref())?;
    say(log, &format!("Building {} from {reference} ({short})…", e.title));
    let mut cmd = Command::new("sh");
    if to_terminal {
        // In the terminal's own process group, so Ctrl+C stops it with rivet-tui, as before.
        end_with_parent(&mut cmd);
    } else {
        cmd.args(["-c", KILL_GROUP, "sh", "sh"]);
    }
    cmd.arg("utilities/rivet-dev")
        .args(["install", &e.id])
        .current_dir(&dir)
        .env("PATH", tool_path())
        .env("XDG_BIN_HOME", local::bin_home())
        // The installer looks for the program in target/ here.
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .env("CARGO_BUILD_JOBS", jobs().to_string())
        .stdin(Stdio::null());
    // Behind everything else the person is doing.
    // SAFETY: setpriority is safe to call between fork and exec.
    unsafe {
        std::os::unix::process::CommandExt::pre_exec(&mut cmd, || {
            libc::setpriority(libc::PRIO_PROCESS, 0, 10);
            Ok(())
        });
    }
    let ok = if to_terminal {
        cmd.status().map_err(|err| t!("build-start", error = err.to_string()))?.success()
    } else {
        // cargo's progress line, with how many crates of how many, though nobody's terminal
        // is on the other end.
        cmd.env("CARGO_TERM_PROGRESS_WHEN", "always").env("CARGO_TERM_PROGRESS_WIDTH", "100").env("CARGO_TERM_COLOR", "never");
        stream(&mut cmd, log, cancel)?
    };
    let cancelled = cancel.is_some_and(Cancel::asked);
    let bin = local::bin_home().join(&e.bin);
    // A commit from before Rivet Files' program was renamed builds `rivet`.
    let bin = if bin.is_file() { bin } else { local::old_program(e).unwrap_or(bin) };
    let checked = if cancelled {
        Err(cancelled_message())
    } else if !ok && to_terminal {
        Err(t!("build-failed-above", app = e.title.as_str(), reference = reference.as_str(), commit = short.as_str()))
    } else if !ok {
        Err(t!("build-failed", app = e.title.as_str(), reference = reference.as_str(), commit = short.as_str()))
    } else {
        match (local::version_of_new(&bin), want_version) {
            (None, _) => Err(t!("build-doesnt-start", path = bin.display().to_string())),
            (Some(v), Some(w)) if v != w => Err(t!("build-wrong-version", got = v.to_string(), want = w.to_string())),
            (Some(v), _) => Ok(v),
        }
    };
    // A compositor puts its session's files under the home folder, as its release does.
    let checked = checked.and_then(|v| {
        if e.kind != Kind::Compositor {
            return Ok(v);
        }
        let mut install = Command::new(&bin);
        install.arg("install").stdin(Stdio::null());
        if !to_terminal {
            install.stdout(Stdio::null()).stderr(Stdio::null());
        }
        let failed = || t!("build-session-files", app = e.title.as_str());
        match install.status() {
            // `rivet-tui build` lists it on the login screen as part of the build; a release's
            // caller does that next, and a password not given leaves the build installed.
            Ok(s) if s.success() => match want {
                Want::Reference(_) => install::list_on_login(e, &|_| {}).map(|()| v),
                Want::Release { .. } => Ok(v),
            },
            _ => Err(failed()),
        }
    });
    match checked {
        Ok(v) => {
            // Rivet Files' old `rivet` goes now that `rivet-files` is in.
            let _ = local::remove_old_program(e);
            backup.done();
            Ok((v, commit))
        }
        Err(err) => {
            remove_half_copies(e);
            say(log, "Putting back what was installed before…");
            Err(backup.restore(e, err))
        }
    }
}

/// Write `v` as the version in a Cargo.toml, over the one it has.
fn stamp_version(manifest: &Path, v: &Version) -> Result<(), String> {
    let text = std::fs::read_to_string(manifest).map_err(|e| e.to_string())?;
    let mut done = false;
    let out: String = text
        .lines()
        .map(|l| {
            if !done && l.starts_with("version = ") {
                done = true;
                format!("version = \"{v}\"\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    std::fs::write(manifest, out).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What's built is named to git, so it's a name and nothing git would take for an option.
    #[test]
    fn a_reference_is_a_branch_tag_or_commit() {
        for r in ["main", "v0.14.1", "rivet-notes-v0.4.2", "capy/some-branch", "abc1234", "0.4.1+build.2"] {
            assert!(plain_reference(r), "{r}");
        }
        for r in ["", "--upload-pack=touch /tmp/x", "-q", "main..other", "a b", "main;id", "ext::sh -c id", "$(id)", "https://example.com/x.git"] {
            assert!(!plain_reference(r), "{r}");
        }
        // Refused before anything is cloned or fetched.
        let dir = std::env::temp_dir().join(format!("rivet-install-ref-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let said = checkout(&dir, "--upload-pack=touch x", &mut |_| {}, None).unwrap_err();
        assert!(said.contains("isn't a branch, tag or commit"), "{said}");
        assert!(!dir.exists());
    }

    #[test]
    fn jobs_are_half_the_processors_and_never_more_than_memory_allows() {
        let gb = |n: u64| Some(n * (1 << 20));
        assert_eq!(jobs_for(4, gb(23)), 2);
        assert_eq!(jobs_for(16, gb(32)), 8);
        assert_eq!(jobs_for(16, gb(8)), 4);
        assert_eq!(jobs_for(1, gb(1)), 1);
        assert_eq!(jobs_for(8, None), 4);
    }

    #[test]
    fn an_old_rust_is_not_enough() {
        assert!(new_enough("1.88.0", "1.88"));
        assert!(new_enough("1.100.1", "1.88"));
        assert!(new_enough("1.99.0-nightly", "1.88"));
        assert!(!new_enough("1.87.0", "1.88"));
    }

    #[test]
    fn cargos_progress_line_says_how_far() {
        assert_eq!(crate_count("    Building [=====>      ] 41/112: wayland-client"), Some((41, 112)));
        assert_eq!(crate_count("   Compiling serde v1.0.0"), None);
    }

    #[test]
    fn each_apps_own_answer_beats_the_switch() {
        let own = parse_own("notes=source\nfiles=download\nedit=maybe\n");
        assert_eq!(own.get("notes"), Some(&true));
        assert_eq!(own.get("files"), Some(&false));
        assert_eq!(own.get("edit"), None);
        assert!(every_app_in("channel=edge\nbuild_from_source=true\n"));
        assert!(!every_app_in("build_from_source=false"));
    }

    #[test]
    fn an_edge_build_is_stamped_with_its_version() {
        let p = std::env::temp_dir().join(format!("rivet-stamp-{}.toml", std::process::id()));
        std::fs::write(&p, "[package]\nversion = \"0.6.0\"\n[x]\nversion = \"1\"\n").unwrap();
        stamp_version(&p, &Version::parse("0.6.1-edge.20261217.gc3aa573").unwrap()).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "[package]\nversion = \"0.6.1-edge.20261217.gc3aa573\"\n[x]\nversion = \"1\"\n");
        let _ = std::fs::remove_file(&p);
    }

    /// Stopping the shell that runs a build stops everything it started, though cargo isn't
    /// its own child.
    #[test]
    fn stopping_the_build_shell_stops_its_grandchildren() {
        let mark = std::env::temp_dir().join(format!("rivet-kill-group-{}", std::process::id()));
        let _ = std::fs::remove_file(&mark);
        let cancel = Cancel::default();
        let c = cancel.clone();
        let t = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(400));
            c.cancel();
        });
        let script = format!("sh -c 'sleep 2; touch {}' ; true", mark.display());
        let ok = stream(Command::new("sh").args(["-c", KILL_GROUP, "sh", "sh", "-c", &script]), &mut |_| {}, Some(&cancel)).unwrap();
        t.join().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(2500));
        assert!(!ok);
        assert!(!mark.exists(), "the grandchild ran on");
    }

    /// The build files can be measured and removed, and not while a build has them.
    #[test]
    fn build_files_are_measured_and_removed() {
        let cache = std::env::temp_dir().join(format!("rivet-build-clean-{}", std::process::id()));
        if !crate::in_its_own_process("build::tests::build_files_are_measured_and_removed", &[("XDG_CACHE_HOME", cache.as_os_str())]) {
            let _ = std::fs::remove_dir_all(&cache);
            return;
        }
        let dir = source_dir();
        std::fs::create_dir_all(dir.join("target/release")).unwrap();
        std::fs::write(dir.join("target/release/x"), vec![1u8; 64 * 1024]).unwrap();
        assert!(disk_use() >= 64 * 1024);
        let busy = install::lock("source").unwrap();
        assert!(clean().is_err() && dir.exists());
        drop(busy);
        clean().unwrap();
        assert!(!dir.exists() && disk_use() == 0);
    }

    #[test]
    fn lines_end_at_carriage_returns() {
        let mut got = Vec::new();
        lines(&b"a\r b  \r\nc\n\nd"[..], |l| got.push(l));
        assert_eq!(got, ["a", " b", "c", "d"]);
    }

    #[test]
    fn cancel_stops_everything_the_command_started() {
        let cancel = Cancel::default();
        let c = cancel.clone();
        let t = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(300));
            c.cancel();
        });
        let start = std::time::Instant::now();
        let mut said = Vec::new();
        let ok = stream(Command::new("sh").args(["-c", "echo started; sleep 30 & wait"]), &mut |l| said.push(l.to_string()), Some(&cancel)).unwrap();
        t.join().unwrap();
        assert!(!ok && cancel.asked());
        assert!(start.elapsed() < std::time::Duration::from_secs(10));
        assert_eq!(said, ["started"]);
    }
}
