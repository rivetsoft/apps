//! Installing or updating an app from its release: download the archive and its checksum, check
//! one against the other, unpack it, and run the installer that comes in it (the same
//! `install.sh` people run by hand: the program goes in ~/.local/bin and the app in the
//! launcher). Everything happens in the cache folder, which is cleared afterwards.
//!
//! What can go wrong is handled on the way: a dropped connection is tried again and carries on
//! from where it stopped (a half download is kept for the next try too), a download that doesn't
//! match its checksum is thrown away, a full disk or a folder that isn't the user's is found
//! before anything is touched, and an installer that fails puts the previous version back.
//! One app is installed by one Rivet Manager at a time (a lock in the cache folder), so the tray
//! and the window can't both be at it.

use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::catalog::{self, Entry, Kind};
use crate::releases::{Asset, Release, Version};
use crate::{local, session};
use rivet_i18n::t;
use std::io::{Read, Seek, Write};
use std::os::unix::process::CommandExt;

/// Where a job is.
#[derive(Clone, Debug, PartialEq)]
pub enum Stage {
    Downloading {
        got: u64,
        total: u64,
    },
    /// The connection dropped: waiting to try again (`attempt` of `of`), from `got`.
    Retrying {
        attempt: u32,
        of: u32,
        got: u64,
        total: u64,
    },
    Checking,
    Installing,
    /// Compiling from source: crates built, of how many (0 of 0 before cargo has said).
    Building {
        done: u32,
        total: u32,
    },
    /// Another build has the source: this one starts after it.
    Waiting,
    /// As many installs as run at once are under way: this one starts when one of them is over.
    Queued,
    /// A build the person stopped; what was installed is still there.
    Cancelled,
    /// The installer failed: the previous version is going back.
    RollingBack,
    /// A compositor: adding it to the login screen, which asks for a password.
    Listing,
    Done(Version),
    /// Installed, but the login screen doesn't list it yet: why, and what to do.
    Unlisted(Version, String),
    Failed(String),
}

impl Stage {
    pub fn finished(&self) -> bool {
        matches!(
            self,
            Stage::Done(_) | Stage::Unlisted(..) | Stage::Failed(_) | Stage::Cancelled
        )
    }

    /// For a progress bar: 0..1 (the download is most of the time).
    pub fn fraction(&self) -> f32 {
        match self {
            Stage::Downloading { got, total } | Stage::Retrying { got, total, .. }
                if *total > 0 =>
            {
                0.85 * (*got as f32 / *total as f32).min(1.0)
            }
            Stage::Downloading { .. } | Stage::Retrying { .. } => 0.0,
            Stage::Building { done, total } if *total > 0 => 0.92 * (*done as f32 / *total as f32).min(1.0),
            Stage::Building { .. } | Stage::Waiting | Stage::Queued => 0.0,
            Stage::Checking => 0.88,
            Stage::Installing => 0.94,
            Stage::RollingBack | Stage::Listing => 0.97,
            Stage::Done(_) | Stage::Unlisted(..) | Stage::Failed(_) | Stage::Cancelled => 1.0,
        }
    }

    pub fn label(&self) -> String {
        match self {
            Stage::Downloading { got, total } if *total > 0 => {
                t!("stage-downloading-of", got = size(*got), total = size(*total))
            }
            Stage::Downloading { .. } => t!("stage-downloading").into(),
            Stage::Retrying { attempt, of, .. } => t!("stage-retrying", attempt = *attempt, of = *of),
            Stage::Building { done, total } if *total > 0 => t!("stage-building-of", done = *done, total = *total),
            Stage::Building { .. } => t!("stage-building").into(),
            Stage::Waiting => t!("stage-waiting").into(),
            Stage::Queued => t!("stage-queued").into(),
            Stage::Cancelled => t!("build-cancelled").into(),
            Stage::Checking => t!("stage-checking").into(),
            Stage::Installing => t!("stage-installing").into(),
            Stage::RollingBack => t!("stage-rolling-back").into(),
            Stage::Listing => t!("stage-listing").into(),
            Stage::Done(v) => t!("stage-installed", version = v.to_string()),
            Stage::Unlisted(_, e) | Stage::Failed(e) => e.clone(),
        }
    }
}

/// "4.2 MB", written the person's language's way.
pub fn size(b: u64) -> String {
    rivet_i18n::fmt::size(b)
}

pub type Progress = Arc<Mutex<Stage>>;

/// How many installs started with [`start`] run at once. Update All starts one for every app
/// with an update: each checks the disk's free space for itself and asks its new program its
/// version, so all of them at once could fill a disk each had room on, or be too slow to answer.
const AT_ONCE: usize = 2;

/// How many are running, and the word that one is over.
static RUNNING: (Mutex<usize>, std::sync::Condvar) = (Mutex::new(0), std::sync::Condvar::new());

/// One of the installs that run at once, until it's dropped.
struct Turn;

impl Turn {
    /// Wait for a turn; `set` hears [`Stage::Queued`] when there's a wait.
    fn wait(set: &dyn Fn(Stage)) -> Turn {
        let (running, over) = &RUNNING;
        let mut n = running.lock().unwrap_or_else(|e| e.into_inner());
        if *n >= AT_ONCE {
            set(Stage::Queued);
        }
        while *n >= AT_ONCE {
            n = over.wait(n).unwrap_or_else(|e| e.into_inner());
        }
        *n += 1;
        Turn
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        let (running, over) = &RUNNING;
        *running.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
        over.notify_one();
    }
}

/// Install this release, picked from a row that saw `saw` installed (see [`update`]), on a thread
/// of its own, [`AT_ONCE`] of them at a time; `wake` is called whenever the stage changes.
pub fn start(e: &Entry, r: &Release, saw: Option<&Version>, wake: impl Fn() + Send + 'static) -> Progress {
    let p: Progress = Arc::new(Mutex::new(Stage::Downloading { got: 0, total: 0 }));
    let (e, r, saw, p2) = (e.clone(), r.clone(), saw.cloned(), p.clone());
    std::thread::Builder::new()
        .name("rivet-install".into())
        .spawn(move || {
            let set = |s: Stage| {
                if let Ok(mut g) = p2.lock() {
                    *g = s;
                }
                wake();
            };
            let _turn = Turn::wait(&set);
            set(Stage::Downloading { got: 0, total: 0 });
            let end = match update(&e, &r, saw.as_ref(), &set) {
                Ok(v) => match list_on_login(&e, &set) {
                    Ok(()) => Stage::Done(v),
                    Err(why) => Stage::Unlisted(v, why),
                },
                Err(err) => Stage::Failed(err),
            };
            set(end);
        })
        .ok();
    p
}

/// Held while an app is being installed, updated or removed. It goes when this is dropped, or
/// when the program holding it ends however it ends.
pub struct Lock(#[allow(dead_code)] std::fs::File);

/// The app's lock, or why it can't be had (another Rivet Manager, or rivetctl, is working on
/// that app). The lock file names the program holding it, so the other can say who.
pub fn lock(id: &str) -> Result<Lock, String> {
    let dir = crate::paths::cache().join("locks");
    std::fs::create_dir_all(&dir)
        .map_err(|err| t!("error-make-folder", path = dir.display().to_string(), error = err.to_string()))?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join(format!("{id}.lock")))
        .map_err(|err| t!("error-lock-file", error = err.to_string()))?;
    // SAFETY: flock on a file descriptor this File owns.
    if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        let mut holder = String::new();
        let _ = f.read_to_string(&mut holder);
        // Rivet Welcome 0.4 and older leave the file empty.
        let holder = match holder.trim() {
            "" => "Rivet Welcome",
            h => h,
        };
        return Err(if holder == crate::host().title {
            t!("lock-busy-same", program = holder)
        } else {
            t!("lock-busy", program = holder)
        });
    }
    let _ = f
        .set_len(0)
        .and_then(|()| f.rewind())
        .and_then(|()| f.write_all(crate::host().title.as_bytes()));
    Ok(Lock(f))
}

impl Drop for Lock {
    fn drop(&mut self) {
        // A program another thread is starting holds a copy of the file until it runs, and a
        // copy keeps the lock. Unlocking lets it go for every copy at once, so the app is free
        // the moment this is dropped.
        // SAFETY: flock on a file descriptor this Lock owns.
        unsafe { libc::flock(self.0.as_raw_fd(), libc::LOCK_UN) };
    }
}

fn work_dir(e: &Entry) -> PathBuf {
    crate::paths::cache().join(format!("downloads/{}", e.id))
}

/// How many times a dropped download is tried before giving up.
const TRIES: u32 = 4;

/// The longest an app's installer is given (a release's takes a second or two).
const INSTALLER_TIME: Duration = Duration::from_secs(300);

/// [`INSTALLER_TIME`], or what a check gives the installer it runs.
fn installer_time() -> Duration {
    #[cfg(test)]
    if let Some(ms) = tests::INSTALLER_MS.with(|m| m.get()) {
        return Duration::from_millis(ms);
    }
    INSTALLER_TIME
}

/// The whole job, blocking. `set` hears each stage. The installed version when it worked.
pub fn run(e: &Entry, r: &Release, set: &dyn Fn(Stage)) -> Result<Version, String> {
    job_or_newer(e, r, None, set)
}

/// The same for an install or update picked from a list made before the app's lock was taken
/// (the window's, the tray's, rivetctl's), where `saw` was installed: once the lock is taken it
/// looks again, and installs nothing over an app kept at another version since, or over a newer
/// version installed in the meantime.
pub fn update(e: &Entry, r: &Release, saw: Option<&Version>, set: &dyn Fn(Stage)) -> Result<Version, String> {
    job_or_newer(e, r, Some(saw), set)
}

/// The job, and once more when the download is gone because the release has another by now: an
/// app's edge release is one release whose build is replaced each night, so a list read before
/// then names a download that isn't there any more.
fn job_or_newer(e: &Entry, r: &Release, saw: Option<Option<&Version>>, set: &dyn Fn(Stage)) -> Result<Version, String> {
    match job(e, r, saw, set) {
        Err(err) if err == gone() => match replaced(e, r) {
            Some(now) => job(e, &now, saw, set),
            None => Err(err),
        },
        other => other,
    }
}

/// What a download that isn't in its release any more is answered with.
fn gone() -> String {
    t!("error-download-missing").into()
}

/// The edge release `r` as it is now, when the list is asked for again and its build is another
/// one. Nothing for any other release, whose downloads don't change, or for an app kept at a
/// version, which goes to no other.
fn replaced(e: &Entry, r: &Release) -> Option<Release> {
    if r.tag != catalog::edge_tag(e) || crate::pin::all().contains_key(&e.id) {
        return None;
    }
    let was = catalog::archive(e, r)?.0.name.clone();
    let now = crate::releases::check().ok()?.into_iter().find(|n| n.tag == r.tag)?;
    (catalog::archive(e, &now)?.0.name != was).then_some(now)
}

/// What's installed now, against what the list saw: Some(version) when the release wanted is
/// installed already.
pub(crate) fn still_wanted(e: &Entry, want: &Version, saw: Option<&Version>) -> Result<Option<Version>, String> {
    let now = local::detect(e);
    if now.is_some()
        && let Some(p) = crate::pin::all().get(&e.id).filter(|p| *p != want)
    {
        return Err(t!("error-kept-at", version = p.to_string()));
    }
    let now = now.and_then(|i| i.version);
    match now {
        n if n.as_ref() == saw => Ok(None),
        Some(n) if n == *want => Ok(Some(n)),
        // A withdrawn version is left for an older one.
        Some(n) if n > *want && !e.yanked.contains(&n) => Err(t!("error-newer-installed", version = n.to_string())),
        _ => Ok(None),
    }
}

fn job(e: &Entry, r: &Release, saw: Option<Option<&Version>>, set: &dyn Fn(Stage)) -> Result<Version, String> {
    if let Some(v) = &e.needs_client {
        let h = crate::host();
        return Err(t!("error-needs-client", app = e.title.as_str(), program = h.title, version = v.to_string()));
    }
    let want = catalog::release_version(e, r).ok_or(t!("error-not-this-apps-release"))?;
    if e.yanked.contains(&want) {
        return Err(t!("error-yanked", app = e.title.as_str(), version = want.to_string()));
    }
    let (asset, sum) = catalog::archive(e, r).ok_or_else(|| t!("error-no-download", release = r.name.as_str(), os = catalog::os(), arch = catalog::arch()))?;
    let sum = sum.ok_or_else(|| t!("error-no-checksum", release = r.name.as_str()))?;
    let _lock = lock(&e.id)?;
    if let Some(saw) = saw
        && let Some(v) = still_wanted(e, &want, saw)?
    {
        return Ok(v);
    }
    local::name_taken(e)?;
    // Copies an installer that was stopped halfway never moved in: with the app's lock held,
    // nothing is writing them now.
    for left in local::unfinished_copies(e) {
        let _ = std::fs::remove_file(left);
    }
    let dir = work_dir(e);
    std::fs::create_dir_all(&dir)
        .map_err(|err| t!("error-make-folder", path = dir.display().to_string(), error = err.to_string()))?;
    // Whatever is there from another release goes; a half download of this one stays, to carry on.
    if let Ok(list) = std::fs::read_dir(&dir) {
        for f in list.flatten() {
            if !f.file_name().to_string_lossy().starts_with(&asset.name) {
                let p = f.path();
                let _ = std::fs::remove_dir_all(&p).or_else(|_| std::fs::remove_file(&p));
            }
        }
    }
    let bin_dir = local::bin_home();
    room(&dir, &bin_dir, asset.size, backup_size(e))?;
    let file = dir.join(&asset.name);
    // A download that stopped keeps what came, so the next try carries on from there.
    fetch(asset, &file, set)?;
    let result = install_from(e, &dir, &file, sum, catalog::signature(r, sum), &want, set);
    let _ = std::fs::remove_dir_all(&dir);
    result
}

/// Checked, unpacked and installed, with the previous version put back if the installer fails.
fn install_from(
    e: &Entry,
    dir: &Path,
    file: &Path,
    sum: &Asset,
    sig: Option<&Asset>,
    want: &Version,
    set: &dyn Fn(Stage),
) -> Result<Version, String> {
    set(Stage::Checking);
    let sum_file = dir.join(&sum.name);
    fetch(sum, &sum_file, &|_| {})?;
    verify(file, &sum_file)?;
    vouched(e, want, file, &sum_file, sig, dir, &crate::signed::keys())?;
    set(Stage::Installing);
    let unpacked = dir.join("unpacked");
    std::fs::create_dir_all(&unpacked).map_err(|err| err.to_string())?;
    quiet(
        // In plain English, so a full disk is known by tar's words for it.
        Command::new("tar")
            .env("LC_ALL", "C")
            .arg("-xzf")
            .arg(file)
            .arg("-C")
            .arg(&unpacked),
        Doing::Unpack,
    )?;
    if e.kind == Kind::Compositor {
        return install_compositor(e, &unpacked, want, set);
    }
    let installer =
        find_installer(&unpacked).ok_or(t!("error-no-installer"))?;
    let folder = installer.parent().unwrap_or(&unpacked).to_path_buf();
    let backup = Backup::take(e, Some(want))?;
    let bin = local::bin_home().join(&e.bin);
    let outcome = run_installer(&installer, &folder, &dir.join("install.log")).and_then(|()| {
        // The program that's there now should be the new one.
        match local::version_of_new(&bin) {
            Some(v) if v == *want => {
                // Rivet Files' old `rivet` goes now that `rivet-files` is in.
                let _ = local::remove_old_program(e);
                Ok(v)
            }
            Some(v) => Err(t!("error-wrong-version", got = v.to_string(), want = want.to_string())),
            None => Err(t!("error-doesnt-start", path = bin.display().to_string())),
        }
    });
    match outcome {
        Ok(v) => {
            backup.done();
            Ok(v)
        }
        Err(err) => {
            set(Stage::RollingBack);
            Err(backup.restore(e, err))
        }
    }
}

/// A compositor's last step: the login screen lists it, asking for a password when its entry is
/// missing or has changed (an update that changes nothing there asks nothing). Nothing to do for
/// anything else. When it can't be done, the whole sentence to show.
pub fn list_on_login(e: &Entry, set: &dyn Fn(Stage)) -> Result<(), String> {
    if e.kind != Kind::Compositor || !session::supported() || !session::status().needs_writing() {
        return Ok(());
    }
    set(Stage::Listing);
    session::add(session::Ask::here()).map_err(|r| t!("error-unlisted", app = e.title.as_str(), reason = r.reason()))
}

/// A compositor's download has its program and no installer to run (Softcore's own asks for
/// root to install for everyone): the program goes in ~/.local/bin, then it puts the session's
/// files under the home folder itself (`softcore install`). The libraries it needs are looked
/// for first, so a computer without them gets their names rather than a program that won't
/// start.
fn install_compositor(
    e: &Entry,
    unpacked: &Path,
    want: &Version,
    set: &dyn Fn(Stage),
) -> Result<Version, String> {
    let program = std::iter::once(unpacked.join(&e.bin))
        .chain(
            std::fs::read_dir(unpacked)
                .into_iter()
                .flatten()
                .flatten()
                .map(|d| d.path().join(&e.bin)),
        )
        .find(|p| p.is_file())
        .ok_or_else(|| t!("error-no-program-in-download", program = e.bin.as_str()))?;
    let missing = missing_libraries(&program);
    if !missing.is_empty() {
        return Err(t!("error-missing-libraries", app = e.title.as_str(), libraries = and_list(&missing), count = missing.len()));
    }
    let backup = Backup::take(e, Some(want))?;
    let bin = local::bin_home().join(&e.bin);
    let outcome = put_program(&program, &bin)
        .and_then(|()| match local::version_of_new(&bin) {
            Some(v) if v == *want => Ok(v),
            Some(v) => Err(t!("error-wrong-version", got = v.to_string(), want = want.to_string())),
            None => Err(t!("error-doesnt-start", path = bin.display().to_string())),
        })
        .and_then(|v| {
            quiet(
                Command::new(&bin).arg("install"),
                Doing::SessionFiles,
            )
            .map(|()| v)
        });
    match outcome {
        Ok(v) => {
            backup.done();
            Ok(v)
        }
        Err(err) => {
            set(Stage::RollingBack);
            Err(backup.restore(e, err))
        }
    }
}

/// Copied beside its place, written through to the disk and moved in, so a copy that is running
/// goes on running, and a power cut just after leaves the old program or the new one, never an
/// empty one under its name.
fn put_program(from: &Path, to: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let beside = to.with_file_name(format!(
        ".{}.rivet-welcome-new",
        to.file_name().unwrap_or_default().to_string_lossy()
    ));
    std::fs::copy(from, &beside)
        .and_then(|_| std::fs::set_permissions(&beside, std::fs::Permissions::from_mode(0o755)))
        .and_then(|()| std::fs::File::open(&beside)?.sync_all())
        .and_then(|()| std::fs::rename(&beside, to))
        .map_err(|err| {
            let _ = std::fs::remove_file(&beside);
            t!("error-put-program", path = to.display().to_string(), error = err.to_string())
        })
}

/// The libraries a program needs that this computer doesn't have, by the names people install
/// them by (`libseat`, `libinput`). The dynamic loader says which of its links are missing;
/// EGL is loaded only once it runs, so it's looked for on its own.
pub fn missing_libraries(program: &Path) -> Vec<String> {
    let mut out: Vec<String> = Command::new("ldd")
        .arg(program)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains("=> not found"))
        .filter_map(|l| l.split_whitespace().next())
        .map(library_name)
        .collect();
    let known = ["ldconfig", "/sbin/ldconfig", "/usr/sbin/ldconfig"]
        .iter()
        .find_map(|p| Command::new(p).arg("-p").stdin(Stdio::null()).output().ok())
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    if let Some(k) = known
        && !k.contains("libEGL.so.1 ")
    {
        out.push("EGL (libEGL)".into());
    }
    out.dedup();
    out
}

/// "libseat.so.1" → "libseat".
fn library_name(soname: &str) -> String {
    soname.split(".so").next().unwrap_or(soname).to_string()
}

use crate::and_list;

/// Free bytes for this user on the disk that holds `p`.
fn free_bytes(p: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(p.as_os_str().as_bytes()).ok()?;
    // SAFETY: statvfs fills the struct it's given; the path is a valid C string.
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    (unsafe { libc::statvfs(c.as_ptr(), &mut s) } == 0)
        .then(|| s.f_bavail as u64 * s.f_frsize as u64)
}

fn device(p: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(p).ok().map(|m| m.dev())
}

/// How much room the backup of what's installed now takes in the cache: every file that would be
/// copied there.
fn backup_size(e: &Entry) -> u64 {
    local::installed_files(e).iter().filter_map(|f| f.symlink_metadata().ok()).filter(|m| m.is_file()).map(|m| m.len()).sum()
}

/// Space and permission, checked before anything is downloaded: the download and what's in it
/// in the cache (about four times the archive) with the backup of what's installed now, and the
/// program where it goes (three times the archive).
fn room(cache: &Path, bin_dir: &Path, archive: u64, backup: u64) -> Result<(), String> {
    let not_yours = || t!("error-not-yours", path = bin_dir.display().to_string(), program = crate::host().title);
    std::fs::create_dir_all(bin_dir).map_err(|_| not_yours())?;
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(bin_dir.as_os_str().as_bytes()).map_err(|_| not_yours())?;
    // SAFETY: access only reads the path.
    if unsafe { libc::access(c.as_ptr(), libc::W_OK) } != 0 {
        return Err(not_yours());
    }
    const SLACK: u64 = 8_000_000;
    let (need_cache, need_bin) = (archive.saturating_mul(4).saturating_add(backup).saturating_add(SLACK), archive.saturating_mul(3).saturating_add(SLACK));
    let short = |dir: &Path, need: u64, free: u64| t!("error-no-space", path = dir.display().to_string(), need = size(need), free = size(free));
    if device(cache).is_some() && device(cache) == device(bin_dir) {
        if let Some(free) = free_bytes(cache)
            && free < need_cache.saturating_add(need_bin)
        {
            return Err(short(cache, need_cache.saturating_add(need_bin), free));
        }
        return Ok(());
    }
    for (d, need) in [(cache, need_cache), (bin_dir, need_bin)] {
        if let Some(free) = free_bytes(d)
            && free < need
        {
            return Err(short(d, need, free));
        }
    }
    Ok(())
}

/// Why one try at a download didn't work.
enum Fail {
    /// The network: worth trying again, from where it stopped.
    Again(String),
    /// Trying again won't help.
    Stop(String),
}

/// Download an asset to `to` (by way of `to.part`), trying again when the connection drops and
/// carrying on from where it stopped. A half download is kept when it gives up, for next time.
fn fetch(asset: &Asset, to: &Path, set: &dyn Fn(Stage)) -> Result<(), String> {
    let part = to.with_file_name(format!("{}.part", asset.name));
    let total = asset.size;
    for attempt in 1..=TRIES {
        match fetch_once(&asset.url, &part, total, set) {
            Ok(()) => {
                return std::fs::rename(&part, to)
                    .map_err(|err| t!("error-keep-download", error = err.to_string()));
            }
            Err(Fail::Stop(e)) => return Err(e),
            Err(Fail::Again(e)) if attempt == TRIES => {
                return Err(t!("error-download-kept-stopping", reason = e));
            }
            Err(Fail::Again(_)) => {
                let got = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
                set(Stage::Retrying {
                    attempt: attempt + 1,
                    of: TRIES,
                    got,
                    total,
                });
                std::thread::sleep(Duration::from_secs(2 * attempt as u64));
            }
        }
    }
    unreachable!("the last try returns")
}

fn fetch_once(url: &str, part: &Path, total: u64, set: &dyn Fn(Stage)) -> Result<(), Fail> {
    let len = || std::fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    let mut have = len();
    if total > 0 && have > total {
        let _ = std::fs::remove_file(part);
        have = 0;
    }
    if total > 0 && have == total {
        return Ok(());
    }
    let mut cmd = Command::new("curl");
    // Fail on HTTP errors (nothing is written then), and give up on a connection that has
    // sent less than 1 kB a second for 30 seconds: it's tried again from where it stopped.
    cmd.args([
        "-fsSL",
        "--proto",
        "=https,http",
        "--proto-redir",
        crate::releases::redirects(url),
        "--connect-timeout",
        "20",
        "--speed-limit",
        "1024",
        "--speed-time",
        "30",
        "-w",
        "%{http_code}",
        "-A",
        &crate::agent(),
    ]);
    if have > 0 {
        cmd.args(["-C", "-"]);
    }
    let mut child = cmd
        .arg("-o")
        .arg(part)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Fail::Stop(crate::releases::no_curl(e)))?;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) => {}
            Err(err) => return Err(Fail::Stop(err.to_string())),
        }
        set(Stage::Downloading { got: len(), total });
        std::thread::sleep(Duration::from_millis(120));
    };
    let read = |p: Option<&mut dyn std::io::Read>| {
        let mut s = String::new();
        if let Some(r) = p {
            let _ = r.read_to_string(&mut s);
        }
        s
    };
    let code: u16 = read(child.stdout.as_mut().map(|r| r as _))
        .trim()
        .parse()
        .unwrap_or(0);
    let err = read(child.stderr.as_mut().map(|r| r as _));
    set(Stage::Downloading { got: len(), total });
    if !status.success() {
        return Err(match (status.code(), code) {
            // Written nothing more: the disk is full.
            (Some(23), _) => {
                let _ = std::fs::remove_file(part);
                Fail::Stop(t!("error-disk-filled", path = part.parent().map(|d| d.display().to_string()).unwrap_or_default()))
            }
            // The server can't carry on from the middle, or the half download doesn't fit:
            // start again from nothing.
            (Some(33), _) | (_, 416) => {
                let _ = std::fs::remove_file(part);
                Fail::Again(t!("retry-from-start").into())
            }
            (_, 404 | 410) => Fail::Stop(gone()),
            (_, 408 | 429 | 500..=599) => Fail::Again(t!("retry-server-answered", code = code.to_string())),
            (_, 400..=499) => Fail::Stop(t!("error-server-refused", code = code.to_string())),
            (Some(6 | 7 | 18 | 28 | 35 | 52 | 55 | 56 | 92), _) => Fail::Again(crate::releases::curl_failure(status.code(), &err, crate::releases::DOWNLOAD_SERVER)),
            (c, _) => Fail::Stop(crate::releases::curl_failure(c, &err, crate::releases::DOWNLOAD_SERVER)),
        });
    }
    let got = len();
    if total > 0 && got != total {
        if got > total {
            let _ = std::fs::remove_file(part);
        }
        return Err(Fail::Again(t!("retry-wrong-size", got = size(got), total = size(total))));
    }
    Ok(())
}

/// The archive's SHA-256 against the one published with it. A download that doesn't match is
/// thrown away with the rest of the work folder.
fn verify(file: &Path, sum_file: &Path) -> Result<(), String> {
    let want = std::fs::read_to_string(sum_file)
        .ok()
        .and_then(|t| t.split_whitespace().next().map(str::to_lowercase))
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or(t!("error-bad-checksum-file"))?;
    let out = Command::new("sha256sum")
        .arg(file)
        .stdin(Stdio::null())
        .output()
        .map_err(|err| t!("error-run-sha256sum", error = err.to_string()))?;
    let got = String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_lowercase();
    if got.is_empty() || got != want {
        return Err(t!("error-checksum-mismatch").into());
    }
    Ok(())
}

/// The checksum the archive was just checked against, held to its signature (`signed`), which
/// is fetched when the release has one and this program has a key to check it with.
fn vouched(e: &Entry, want: &Version, file: &Path, sum_file: &Path, sig: Option<&Asset>, dir: &Path, keys: &[[u8; 32]]) -> Result<bool, String> {
    let sum = std::fs::read_to_string(sum_file).map_err(|_| t!("error-bad-checksum-file"))?;
    let sig = match sig.filter(|_| !keys.is_empty()) {
        Some(s) => {
            let to = dir.join(&s.name);
            fetch(s, &to, &|_| {})?;
            Some(std::fs::read_to_string(&to).map_err(|_| t!("error-signature-bad"))?)
        }
        None => None,
    };
    let archive = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    crate::signed::check(e, want, &archive, &sum, sig.as_deref(), keys)
}

/// The installer: in the archive's one folder, or at its top.
fn find_installer(dir: &Path) -> Option<PathBuf> {
    let top = dir.join("install.sh");
    if top.is_file() {
        return Some(top);
    }
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|d| d.path().join("install.sh"))
        .find(|p| p.is_file())
}

/// The size of everything in a folder: what an installer is about to put in place.
fn folder_size(dir: &Path) -> u64 {
    let mut total = 0;
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        match f.file_type() {
            Ok(t) if t.is_dir() => total += folder_size(&f.path()),
            Ok(t) if t.is_file() => total += f.metadata().map(|m| m.len()).unwrap_or(0),
            _ => {}
        }
    }
    total
}

/// Whether a command that failed, having printed `said`, failed because the disk is full. The
/// words for it come in the person's language from cp and tar and in English from Rivet's own
/// programs, and an installer's last line is its own ("Couldn't put…"), so every line is looked
/// at, and so is the room left where `putting` bytes were going: less than that is a full disk
/// whatever was said.
fn disk_full(said: &str, into: &Path, putting: u64) -> bool {
    said.contains("No space left") || (putting > 0 && free_bytes(into).is_some_and(|free| free < putting))
}

/// Run the archive's installer, into the same folder Rivet Manager looks in, given a few
/// minutes. Its output goes to `log`; when it fails, the last line says why, unless the disk
/// is full (what's in `folder` is what it had to put in place).
fn run_installer(installer: &Path, folder: &Path, log: &Path) -> Result<(), String> {
    let out = std::fs::File::create(log).map_err(|err| t!("error-install", error = err.to_string()))?;
    let err = out
        .try_clone()
        .map_err(|err| t!("error-install", error = err.to_string()))?;
    let mut child = Command::new("sh")
        .arg(installer)
        .current_dir(folder)
        .env("XDG_BIN_HOME", local::bin_home())
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        // In a group of its own, so running out of time stops what it started with it.
        .process_group(0)
        .spawn()
        .map_err(|err| t!("error-start-installer", error = err.to_string()))?;
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if start.elapsed() < installer_time() => {
                std::thread::sleep(Duration::from_millis(100))
            }
            _ => {
                // The shell and everything it started (cp, the app adding its launcher entry):
                // left running, they would go on writing under the version put back.
                // SAFETY: kill on the process group this child leads.
                unsafe { libc::kill(-(child.id() as i32), libc::SIGKILL) };
                let _ = child.kill();
                let _ = child.wait();
                return Err(t!("error-installer-timeout").into());
            }
        }
    };
    if status.success() {
        return Ok(());
    }
    let text = std::fs::read_to_string(log).unwrap_or_default();
    let line = text
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim()
        .to_string();
    Err(if disk_full(&text, &local::bin_home(), folder_size(folder)) {
        t!("error-disk-full").into()
    } else if line.is_empty() {
        t!("error-installer-failed").into()
    } else {
        t!("error-installer-failed-said", line = line)
    })
}

/// Where an app's backup is kept until the job that took it is over: outside the download's
/// folder, so a job that never got to put it back leaves it for the next one.
fn backup_dir(id: &str) -> PathBuf {
    crate::paths::cache().join("backup").join(id)
}

/// The app's backup goes: it was removed, so there's nothing to go back to.
pub(crate) fn forget_backup(id: &str) {
    let _ = std::fs::remove_dir_all(backup_dir(id));
}

/// The version an install or a build of this app was putting in when it was cut off (its window
/// closed by force, the power went, putting things back failed): its backup is still here, and
/// no job holds the app. Some(None) for a backup from before backups said what they were for.
pub fn interrupted(e: &Entry) -> Option<Option<Version>> {
    let into = backup_dir(&e.id);
    if !into.join("saved").is_file() {
        return None;
    }
    // A job at work on the app has its backup here too: only one nobody holds was left behind.
    let _free = lock(&e.id).ok()?;
    Backup::load(&into).map(|b| b.to)
}

/// Written through to the disk, so a power cut after this can't leave it empty.
fn synced(p: &Path) -> std::io::Result<()> {
    std::fs::File::open(p)?.sync_all()
}

/// What a file was: copied into the backup (and how big the copy is, once backups said), or a
/// link to somewhere.
enum Saved {
    Copy(PathBuf, Option<u64>),
    Link(PathBuf),
}

/// What a backup's list starts with since it says what the job was installing and how big each
/// copy is. One from before starts with the version that was there.
const LIST: &[u8] = b"rivet-backup 2";

/// What the app had on this computer before an install or a build, kept to put back if it fails.
pub struct Backup {
    /// Each file, and what it was.
    saved: Vec<(PathBuf, Saved)>,
    /// The version that was there; None when it wasn't installed.
    had: Option<Version>,
    existed: bool,
    /// The version the job that holds it is installing, when it's known.
    to: Option<Version>,
    into: PathBuf,
}

impl Backup {
    /// Keep what the app has now, before a job that installs `to`.
    pub fn take(e: &Entry, to: Option<&Version>) -> Result<Backup, String> {
        let into = backup_dir(&e.id);
        // A job before this one stopped before it was over (its window closed, rivetctl
        // stopped, or putting things back failed): what's here now may be half of an install,
        // so what that job kept is what this one goes back to. It's this job's backup now.
        if let Some(mut b) = Backup::load(&into) {
            b.to = to.cloned();
            b.write().map_err(|err| t!("error-backup", error = err.to_string()))?;
            return Ok(b);
        }
        let _ = std::fs::remove_dir_all(&into);
        let bin = local::bin_home().join(&e.bin);
        // Installed under the program's old name (Rivet Files' `rivet`), which the update takes away.
        let old = local::old_program(e).filter(|_| !bin.is_file());
        // Installed under the app's name from before a rename (Rivet Welcome), which runs it too.
        let was = e.was.as_deref().map(|w| local::bin_home().join(w)).filter(|p| p.is_file());
        let program = [Some(bin.clone()).filter(|p| p.is_file()), old, was].into_iter().flatten().next();
        let existed = program.is_some();
        let files = if existed { local::installed_files(e) } else { Vec::new() };
        // Half a backup is none: it goes, rather than staying in the cache (a full disk).
        let keep = |err: std::io::Error, f: &Path| {
            let _ = std::fs::remove_dir_all(&into);
            t!("error-backup-file", path = f.display().to_string(), error = err.to_string())
        };
        std::fs::create_dir_all(&into).map_err(|err| t!("error-backup", error = err.to_string()))?;
        let mut saved = Vec::new();
        for (i, f) in files.into_iter().enumerate() {
            let s = if f.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) {
                Saved::Link(std::fs::read_link(&f).map_err(|err| keep(err, &f))?)
            } else {
                let copy = into.join(i.to_string());
                let size = std::fs::copy(&f, &copy).and_then(|n| synced(&copy).map(|()| n)).map_err(|err| keep(err, &f))?;
                Saved::Copy(copy, Some(size))
            };
            saved.push((f, s));
        }
        let b = Backup { saved, had: program.and_then(|p| local::version_of(&p)), existed, to: to.cloned(), into };
        b.write().map_err(|err| {
            let _ = std::fs::remove_dir_all(&b.into);
            t!("error-backup", error = err.to_string())
        })?;
        Ok(b)
    }

    /// The list of what's kept, written last and through to the disk: a backup without one was
    /// never finished.
    fn write(&self) -> std::io::Result<()> {
        use std::os::unix::ffi::OsStrExt;
        let mut out: Vec<u8> = Vec::new();
        let mut field = |b: &[u8]| {
            out.extend_from_slice(b);
            out.push(0);
        };
        let version = |v: &Option<Version>| v.as_ref().map(|v| v.to_string()).unwrap_or_default();
        field(LIST);
        field(version(&self.had).as_bytes());
        field(if self.existed { b"1" } else { b"0" });
        field(version(&self.to).as_bytes());
        for (orig, s) in &self.saved {
            let (kind, what, size) = match s {
                Saved::Copy(p, size) => (b"copy", p, *size),
                Saved::Link(p) => (b"link", p, None),
            };
            field(kind);
            field(what.as_os_str().as_bytes());
            field(orig.as_os_str().as_bytes());
            field(size.map(|n| n.to_string()).unwrap_or_default().as_bytes());
        }
        let list = self.into.join("saved");
        let part = self.into.join("saved.part");
        let mut f = std::fs::File::create(&part)?;
        f.write_all(&out)?;
        f.sync_all()?;
        std::fs::rename(part, list)?;
        // The folder's own entry for it, where the system can.
        let _ = synced(&self.into);
        Ok(())
    }

    fn load(into: &Path) -> Option<Backup> {
        use std::os::unix::ffi::OsStrExt;
        let text = std::fs::read(into.join("saved")).ok()?;
        let mut fields = text.split(|b| *b == 0);
        let path = |b: &[u8]| PathBuf::from(std::ffi::OsStr::from_bytes(b));
        let version = |b: &[u8]| Version::parse(&String::from_utf8_lossy(b));
        let first = fields.next()?;
        let sized = first == LIST;
        let had = version(if sized { fields.next()? } else { first });
        let existed = fields.next()? == b"1";
        let to = if sized { version(fields.next()?) } else { None };
        let mut saved = Vec::new();
        while let Some(kind) = fields.next().filter(|k| !k.is_empty()) {
            let (what, orig) = (path(fields.next()?), path(fields.next()?));
            let size = if sized { String::from_utf8_lossy(fields.next()?).parse::<u64>().ok() } else { None };
            let s = match kind {
                // A copy that's gone, or isn't the size it was written at (a power cut, a full
                // disk), is nothing to put back over a program.
                b"copy" if std::fs::metadata(&what).is_ok_and(|m| m.is_file() && size.is_none_or(|n| m.len() == n)) => Saved::Copy(what, size),
                b"link" => Saved::Link(what),
                _ => return None,
            };
            saved.push((orig, s));
        }
        Some(Backup { saved, had, existed, to, into: into.to_path_buf() })
    }

    /// The job worked: the backup goes.
    pub fn done(self) {
        let _ = std::fs::remove_dir_all(&self.into);
    }

    /// Put things back as they were, and say so after `err` (what went wrong). Each file goes
    /// back in place first, then whatever the failed job added goes, so the app is never
    /// missing on the way. The backup stays until it's all back.
    pub fn restore(self, e: &Entry, err: String) -> String {
        let mut failed = None;
        for (orig, s) in &self.saved {
            // Beside it, then renamed over: never half a file where the program goes.
            let tmp = orig.with_file_name(format!(".{}.rivet-welcome-restore", orig.file_name().unwrap_or_default().to_string_lossy()));
            let _ = std::fs::remove_file(&tmp);
            let r = orig
                .parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| match s {
                    // As a second name for the copy where that can be, which needs no room on a
                    // full disk; copied where the backup is on another one.
                    Saved::Copy(copy, _) => std::fs::hard_link(copy, &tmp).or_else(|_| std::fs::copy(copy, &tmp).map(|_| ())),
                    Saved::Link(to) => std::os::unix::fs::symlink(to, &tmp),
                })
                .and_then(|()| std::fs::rename(&tmp, orig));
            if let Err(x) = r {
                let _ = std::fs::remove_file(&tmp);
                failed.get_or_insert(format!("{}: {x}", orig.display()));
            }
        }
        let kept: std::collections::HashSet<&PathBuf> = self.saved.iter().map(|(p, _)| p).collect();
        for f in local::installed_files(e) {
            if !kept.contains(&f)
                && let Err(x) = std::fs::remove_file(&f)
                && local::is_program(&f)
            {
                failed.get_or_insert(format!("{}: {x}", f.display()));
            }
        }
        local::entries_changed();
        let ok = failed.is_none();
        let said = if !self.existed {
            match failed {
                None => t!("restore-nothing-left", error = err),
                Some(c) => t!("restore-some-left", error = err, detail = c),
            }
        } else {
            let had = self.had.as_ref().map(|v| format!("{} {v}", e.title)).unwrap_or_else(|| e.title.clone());
            match failed {
                None => t!("restore-back", error = err, app = had),
                Some(x) => t!("restore-failed", error = err, app = had, detail = x),
            }
        };
        if ok {
            self.done();
        }
        said
    }
}

/// What a command run with [quiet] does, which its errors name.
#[derive(Clone, Copy)]
enum Doing {
    Unpack,
    SessionFiles,
}

impl Doing {
    /// It failed: `line` is why, when something says, and `full` when the disk is.
    fn failed(self, line: Option<String>, full: bool) -> String {
        match (self, line, full) {
            (Doing::Unpack, _, true) => t!("error-unpack-full").into(),
            (Doing::Unpack, Some(l), _) => t!("error-unpack-said", line = l),
            (Doing::Unpack, None, _) => t!("error-unpack").into(),
            (Doing::SessionFiles, _, true) => t!("error-session-files-full").into(),
            (Doing::SessionFiles, Some(l), _) => t!("error-session-files-said", line = l),
            (Doing::SessionFiles, None, _) => t!("error-session-files").into(),
        }
    }
}

/// Run a command; on failure, its last line of output says why.
fn quiet(cmd: &mut Command, what: Doing) -> Result<(), String> {
    let out = cmd
        .stdin(Stdio::null())
        .output()
        .map_err(|err| what.failed(Some(err.to_string()), false))?;
    if out.status.success() {
        return Ok(());
    }
    let text =
        String::from_utf8_lossy(&out.stderr).to_string() + &String::from_utf8_lossy(&out.stdout);
    let line = text
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim()
        .to_string();
    Err(what.failed(Some(line.clone()).filter(|l| !l.is_empty()), text.contains("No space left")))
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        /// How long this thread's installers are given, in milliseconds, in place of INSTALLER_TIME.
        pub(super) static INSTALLER_MS: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
    }

    /// An installer that runs out of time is stopped with everything it started, so nothing
    /// goes on writing after the old version is put back.
    #[test]
    fn an_installer_out_of_time_stops_with_what_it_started() {
        let dir = std::env::temp_dir().join(format!("rivet-install-timeout-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (script, mark) = (dir.join("install.sh"), dir.join("ran-on"));
        std::fs::write(&script, format!("(sleep 2; touch '{}') &\nsleep 30\n", mark.display())).unwrap();
        INSTALLER_MS.with(|m| m.set(Some(300)));
        let started = Instant::now();
        let said = run_installer(&script, &dir, &dir.join("install.log"));
        INSTALLER_MS.with(|m| m.set(None));
        assert_eq!(said, Err(t!("error-installer-timeout").into()));
        assert!(started.elapsed() < Duration::from_secs(10), "it didn't wait for the installer");
        std::thread::sleep(Duration::from_millis(3000));
        assert!(!mark.exists(), "what the installer started ran on");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A program that says it's `says` when asked its version.
    fn program(p: &Path, says: &str) {
        let _ = std::fs::remove_file(p);
        std::fs::write(p, format!("#!/bin/sh\necho '{says}'\n")).unwrap();
        std::fs::set_permissions(p, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    }

    /// After its checksum, a download is held to its signature: one that has to be signed and
    /// isn't stops here, before anything is unpacked.
    #[test]
    fn an_unsigned_download_stops_before_its_unpacked() {
        let dir = std::env::temp_dir().join(format!("rivet-install-vouched-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("rivet-notes-0.5.0-x86_64-linux.tar.gz");
        let sum_file = dir.join("rivet-notes-0.5.0-x86_64-linux.tar.gz.sha256");
        std::fs::write(&sum_file, format!("{}  rivet-notes-0.5.0-x86_64-linux.tar.gz\n", "ab".repeat(32))).unwrap();
        let mut notes = catalog::known().into_iter().find(|e| e.id == "notes").unwrap();
        let (new, old) = (Version::parse("0.5.0").unwrap(), Version::parse("0.4.2").unwrap());
        let key = [[7u8; 32]];
        // Not signed yet, or a program with no key: the checksum is all there is, as before.
        assert_eq!(vouched(&notes, &new, &file, &sum_file, None, &dir, &key), Ok(false));
        notes.signed_from = Version::parse("0.5.0");
        assert_eq!(vouched(&notes, &new, &file, &sum_file, None, &dir, &[]), Ok(false));
        assert_eq!(vouched(&notes, &old, &file, &sum_file, None, &dir, &key), Ok(false), "a release from before signing");
        let said = vouched(&notes, &new, &file, &sum_file, None, &dir, &key).unwrap_err();
        assert!(said.contains("isn't signed"), "{said}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Rivet Welcome updating to Rivet Manager, failing: Rivet Welcome is put back as it was,
    /// and what the update added goes (STE-445). A job that stops before it's over leaves its
    /// backup, and the next one goes back to that rather than to the half install.
    #[test]
    fn a_failed_update_puts_back_what_was_there() {
        let home = std::env::temp_dir().join(format!("rivet-install-restore-{}", std::process::id()));
        let (bin, data, config, cache) = (home.join("bin"), home.join("data"), home.join("config"), home.join("cache"));
        if !crate::in_its_own_process("install::tests::a_failed_update_puts_back_what_was_there", &[("XDG_BIN_HOME", bin.as_os_str()), ("XDG_DATA_HOME", data.as_os_str()), ("XDG_CONFIG_HOME", config.as_os_str()), ("XDG_CACHE_HOME", cache.as_os_str())]) {
            return;
        }
        let home = PathBuf::from(std::env::var_os("XDG_BIN_HOME").unwrap()).parent().unwrap().to_path_buf();
        let (bin, data) = (home.join("bin"), home.join("data"));
        let _ = std::fs::remove_dir_all(&home);
        for d in [bin.clone(), data.join("applications"), data.join("icons/hicolor/scalable/apps")] {
            std::fs::create_dir_all(d).unwrap();
        }
        let k = catalog::known();
        let manager = k.iter().find(|e| e.kind == Kind::Manager).unwrap();
        let entry = |name: &str| data.join(format!("applications/{name}.desktop"));
        let launcher = |name: &str| std::fs::write(entry(name), format!("[Desktop Entry]\nExec=\"{}\"\n", bin.join(name).display())).unwrap();

        program(&bin.join("rivet-welcome"), "Rivet Welcome 0.4.0");
        launcher("rivet-welcome");
        let icon = data.join("icons/hicolor/scalable/apps/rivet-welcome.svg");
        std::fs::write(&icon, "<svg/>").unwrap();
        let backup = Backup::take(manager, Version::parse("0.5.1").as_ref()).unwrap();
        assert_eq!(interrupted(manager), Some(Version::parse("0.5.1")), "nobody holds the app, so it reads as cut off");
        program(&bin.join("rivet-manager"), "Rivet Manager 0.5.1");
        launcher("rivet-manager");
        std::fs::remove_file(bin.join("rivet-welcome")).unwrap();
        std::os::unix::fs::symlink("rivet-manager", bin.join("rivet-welcome")).unwrap();
        let said = backup.restore(manager, "it broke".into());
        assert_eq!(said, "it broke. Rivet Manager 0.4.0 is back as it was");
        assert_eq!(local::version_of(&bin.join("rivet-welcome")), Version::parse("0.4.0"), "Rivet Welcome is back");
        assert!(entry("rivet-welcome").is_file() && icon.is_file(), "with its launcher entry and icon");
        assert!(!bin.join("rivet-manager").exists() && !entry("rivet-manager").exists(), "what the update added went");
        assert!(!backup_dir(&manager.id).exists(), "the backup goes once it's all back");
        assert_eq!(interrupted(manager), None);

        // Rivet Reader, its library with it, and a job that stopped halfway.
        let reader = k.iter().find(|e| e.id == "reader").unwrap();
        let lib = home.join("lib/rivet-reader");
        std::fs::create_dir_all(&lib).unwrap();
        program(&bin.join("rivet-reader"), "Rivet Reader 0.2.0");
        std::fs::write(lib.join("libpdfium.so"), "old").unwrap();
        drop(Backup::take(reader, Version::parse("0.3.0").as_ref()).unwrap());
        program(&bin.join("rivet-reader"), "Rivet Reader 0.3.0");
        std::fs::write(lib.join("libpdfium.so"), "half").unwrap();
        std::fs::write(lib.join("libnew.so"), "new").unwrap();
        // What it was installing is known, so the app can say its install didn't finish; while
        // a job holds the app, its backup is that job's and nothing was cut off.
        assert_eq!(interrupted(reader), Some(Version::parse("0.3.0")));
        let held = lock(&reader.id).unwrap();
        assert_eq!(interrupted(reader), None);
        drop(held);
        let backup = Backup::take(reader, Version::parse("0.3.1").as_ref()).unwrap();
        assert_eq!(interrupted(reader), Some(Version::parse("0.3.1")), "the next job's now");
        assert!(backup.restore(reader, "it broke".into()).ends_with("Rivet Reader 0.2.0 is back as it was"));
        assert_eq!(local::version_of(&bin.join("rivet-reader")), Version::parse("0.2.0"));
        assert_eq!(std::fs::read_to_string(lib.join("libpdfium.so")).unwrap(), "old");
        assert!(!lib.join("libnew.so").exists());
        assert_eq!(interrupted(reader), None);

        // A copy that isn't the size it was written at is nothing to put back: the backup is
        // no use, and the next job keeps what's there now.
        drop(Backup::take(reader, None).unwrap());
        let kept = backup_dir(&reader.id);
        assert!(Backup::load(&kept).is_some_and(|b| b.to.is_none() && b.had == Version::parse("0.2.0")));
        let copy = std::fs::read_dir(&kept).unwrap().flatten().map(|f| f.path()).find(|p| p.file_name().is_some_and(|n| n != "saved")).unwrap();
        std::fs::write(&copy, "cut short").unwrap();
        assert!(Backup::load(&kept).is_none() && interrupted(reader).is_none());
        drop(Backup::take(reader, None).unwrap());
        assert!(Backup::load(&kept).is_some(), "taken again from what's there");
        // A list from before lists said what they were for is still read.
        {
            use std::os::unix::ffi::OsStrExt;
            let program = bin.join("rivet-reader");
            let fields: [&[u8]; 5] = [b"0.2.0", b"1", b"copy", copy.as_os_str().as_bytes(), program.as_os_str().as_bytes()];
            std::fs::write(kept.join("saved"), fields.iter().flat_map(|f| f.iter().copied().chain([0u8])).collect::<Vec<u8>>()).unwrap();
        }
        assert!(Backup::load(&kept).is_some_and(|b| b.to.is_none() && b.existed && b.had == Version::parse("0.2.0") && b.saved.len() == 1));
        assert_eq!(interrupted(reader), Some(None));
        forget_backup(&reader.id);

        // Nothing there before: nothing is left.
        let notes = k.iter().find(|e| e.id == "notes").unwrap();
        let backup = Backup::take(notes, None).unwrap();
        program(&bin.join("rivet-notes"), "Rivet Notes 0.3.0");
        launcher("rivet-notes");
        assert_eq!(backup.restore(notes, "it broke".into()), "it broke. Nothing was left installed");
        assert!(!bin.join("rivet-notes").exists() && !entry("rivet-notes").exists());

        // Copies an installer never got to move in (it was stopped halfway) are found beside
        // the program and among its libraries, and nothing else is.
        let stale = [bin.join(".rivet-reader.rivet-new-4242"), lib.join("libpdfium.so.rivet-new-4242")];
        for f in stale.iter().chain(&[bin.join(".rivet-reader.rivet-new-"), bin.join(".rivet-notes.rivet-new-7"), lib.join("libother.so")]) {
            std::fs::write(f, "half").unwrap();
        }
        let mut found = local::unfinished_copies(reader);
        found.sort();
        assert_eq!(found, stale);
        let _ = std::fs::remove_dir_all(&home);
    }

    /// An edge build named by a list read before the night's build replaced it: the list is
    /// asked for again and the build that's there now is the one. A release with a version of
    /// its own, and an edge release that still holds the same build, are left as they failed.
    #[test]
    fn an_edge_build_that_was_replaced_is_looked_for_again() {
        let root = std::env::temp_dir().join(format!("rivet-install-replaced-{}", std::process::id()));
        let (list, cache) = (root.join("releases.json"), root.join("cache"));
        if !crate::in_its_own_process("install::tests::an_edge_build_that_was_replaced_is_looked_for_again", &[("RIVET_WELCOME_RELEASES", list.as_os_str()), ("XDG_CACHE_HOME", cache.as_os_str()), ("RIVET_WELCOME_INSTALLED", "".as_ref())]) {
            let _ = std::fs::remove_dir_all(&root);
            return;
        }
        let list = PathBuf::from(std::env::var_os("RIVET_WELCOME_RELEASES").unwrap());
        std::fs::create_dir_all(list.parent().unwrap().join("cache")).unwrap();
        let notes = catalog::known().into_iter().find(|e| e.id == "notes").unwrap();
        let build = |v: &str| format!("{}-{v}-{}-{}.tar.gz", notes.dist, catalog::arch(), catalog::os());
        let json = |tag: &str, v: &str| {
            let name = build(v);
            serde_json::json!([{"tag_name": tag, "name": "Rivet Notes", "prerelease": true, "assets": [
                {"name": name, "browser_download_url": format!("https://example.com/{name}"), "size": 10},
                {"name": format!("{name}.sha256"), "browser_download_url": format!("https://example.com/{name}.sha256"), "size": 10},
            ]}])
            .to_string()
        };
        let (edge, last, tonight) = (catalog::edge_tag(&notes), "0.7.1-edge.20261225.g1111111", "0.7.1-edge.20261226.g2222222");
        let read = crate::releases::parse(&json(&edge, last)).unwrap().remove(0);
        assert_eq!(catalog::archive(&notes, &read).unwrap().0.name, build(last));
        // The same build is still the one there: nothing else to try.
        std::fs::write(&list, json(&edge, last)).unwrap();
        assert!(replaced(&notes, &read).is_none());
        // Tonight's build took its place.
        std::fs::write(&list, json(&edge, tonight)).unwrap();
        let now = replaced(&notes, &read).expect("the build there now");
        assert_eq!(catalog::release_version(&notes, &now), Version::parse(tonight));
        // A release with a version of its own never changes what it holds.
        let tag = format!("{}0.7.0", notes.tag_prefix);
        let full = crate::releases::parse(&json(&tag, "0.7.0")).unwrap().remove(0);
        std::fs::write(&list, json(&tag, "0.7.1")).unwrap();
        assert!(replaced(&notes, &full).is_none());
    }

    /// An update picked from a list made earlier looks again once it has the app's lock: an app
    /// kept at its version since stays there, and a newer version installed in the meantime isn't
    /// replaced by an older one (STE-445).
    #[test]
    fn an_update_from_an_older_list_looks_again() {
        if !crate::in_its_own_process("install::tests::an_update_from_an_older_list_looks_again", &[("RIVET_WELCOME_INSTALLED", "files=0.5.0,notes=0.3.0".as_ref()), ("RIVET_WELCOME_PINS", "notes=0.3.0".as_ref())]) {
            return;
        }
        let k = catalog::known();
        let (files, notes) = (k.iter().find(|e| e.id == "files").unwrap(), k.iter().find(|e| e.id == "notes").unwrap());
        let v = |s: &str| Version::parse(s).unwrap();
        assert!(still_wanted(files, &v("0.4.1"), Some(&v("0.4.0"))).unwrap_err().contains("newer"), "the tray installed 0.5.0 since");
        assert_eq!(still_wanted(files, &v("0.5.0"), Some(&v("0.4.0"))), Ok(Some(v("0.5.0"))), "installed already");
        assert_eq!(still_wanted(files, &v("0.5.0"), Some(&v("0.5.0"))), Ok(None), "installing it again");
        assert_eq!(still_wanted(files, &v("0.6.0"), Some(&v("0.4.0"))), Ok(None));
        assert!(still_wanted(notes, &v("0.4.0"), Some(&v("0.3.0"))).unwrap_err().contains("kept at 0.3.0"));
        let withdrawn = Entry { yanked: vec![v("0.5.0")], ..files.clone() };
        assert_eq!(still_wanted(&withdrawn, &v("0.4.1"), Some(&v("0.4.0"))), Ok(None), "0.5.0 was withdrawn, so the older one goes in");
    }

    /// The installer puts each library in beside the old one and moves it in, so a Rivet Reader
    /// that has the old one loaded keeps reading it (STE-446).
    #[test]
    fn the_installer_moves_libraries_in() {
        let base = std::env::temp_dir().join(format!("rivet-install-libs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (download, bin, lib) = (base.join("download"), base.join("home/bin"), base.join("home/lib/rivet-reader"));
        std::fs::create_dir_all(download.join("lib/rivet-reader")).unwrap();
        std::fs::create_dir_all(&lib).unwrap();
        let script = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../utilities/lib/install-app.sh")).unwrap();
        std::fs::write(download.join("install.sh"), script.replace("@BIN@", "rivet-reader").replace("@TITLE@", "Rivet Reader")).unwrap();
        program(&download.join("rivet-reader"), "Rivet Reader 0.3.0");
        std::fs::write(download.join("lib/rivet-reader/libpdfium.so"), "new").unwrap();
        std::fs::write(lib.join("libpdfium.so"), "old").unwrap();
        let mut loaded = std::fs::File::open(lib.join("libpdfium.so")).unwrap();
        let out = Command::new("sh").arg(download.join("install.sh")).env("XDG_BIN_HOME", &bin).env("RIVET_INSTALL_LAUNCHER", "").output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(std::fs::read_to_string(lib.join("libpdfium.so")).unwrap(), "new");
        let mut text = String::new();
        loaded.read_to_string(&mut text).unwrap();
        assert_eq!(text, "old", "the open one wasn't written over");
        assert_eq!(std::fs::read_dir(&lib).unwrap().count(), 1, "nothing left beside it");
        assert_eq!(local::version_of(&bin.join("rivet-reader")), Version::parse("0.3.0"));
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A compositor's program goes in whole: over the one that's there, runnable, with nothing
    /// left beside it.
    #[test]
    fn a_program_is_moved_in_whole() {
        let dir = std::env::temp_dir().join(format!("rivet-install-put-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        let (new, to) = (dir.join("new"), dir.join("bin/softcore"));
        program(&to, "softcore 0.8.0");
        program(&new, "softcore 0.9.0");
        put_program(&new, &to).unwrap();
        assert_eq!(local::version_of(&to), Version::parse("0.9.0"));
        assert_eq!(std::fs::read_dir(dir.join("bin")).unwrap().count(), 1, "nothing left beside it");
        // Nowhere to put it: the one that's there stays, and nothing is left beside it.
        assert!(put_program(&dir.join("missing"), &to).is_err());
        assert_eq!(local::version_of(&to), Version::parse("0.9.0"));
        assert_eq!(std::fs::read_dir(dir.join("bin")).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn checksums() {
        let dir = std::env::temp_dir().join(format!("rivet-welcome-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("a.tar.gz");
        std::fs::write(&f, b"hello").unwrap();
        let s = dir.join("a.tar.gz.sha256");
        std::fs::write(
            &s,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824  a.tar.gz\n",
        )
        .unwrap();
        assert!(verify(&f, &s).is_ok());
        // Upper case is the same sum.
        std::fs::write(
            &s,
            "2CF24DBA5FB0A30E26E83B2AC5B9E29E1B161E5C1FA7425E73043362938B9824  a.tar.gz\n",
        )
        .unwrap();
        assert!(verify(&f, &s).is_ok());
        let wrong = "1cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824  a.tar.gz\n";
        std::fs::write(&s, wrong).unwrap();
        assert!(verify(&f, &s).unwrap_err().contains("doesn't match"));
        // Not a checksum at all (an error page, an empty file).
        for junk in ["00  a.tar.gz\n", "", "<html>Not Found</html>"] {
            std::fs::write(&s, junk).unwrap();
            assert!(verify(&f, &s).unwrap_err().contains("isn't valid"), "{junk}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Installs started together take turns: one past the number that run at once says it's
    /// waiting, and goes when one of them is over.
    #[test]
    fn installs_take_turns() {
        let held: Vec<Turn> = (0..AT_ONCE).map(|_| Turn::wait(&|_| {})).collect();
        let (tx, rx) = std::sync::mpsc::channel();
        let waiter = std::thread::spawn(move || {
            let _turn = Turn::wait(&|s| {
                let _ = tx.send(s);
            });
        });
        assert_eq!(rx.recv_timeout(Duration::from_secs(20)), Ok(Stage::Queued));
        assert!(!waiter.is_finished(), "it waits while they run");
        assert_eq!(Stage::Queued.label(), "Waiting for its turn…");
        assert!(!Stage::Queued.finished() && Stage::Queued.fraction() == 0.0);
        drop(held);
        waiter.join().unwrap();
        // Nothing is left held: as many as run at once start without a wait.
        let again: Vec<Turn> = (0..AT_ONCE).map(|_| Turn::wait(&|_| panic!("a free turn doesn't wait"))).collect();
        drop(again);
    }

    #[test]
    fn locks_keep_one_at_a_time() {
        let id = format!("test-{}", std::process::id());
        let first = lock(&id).unwrap();
        assert!(lock(&id).is_err());
        drop(first);
        assert!(lock(&id).is_ok());
    }

    /// A program forked while the lock is held (curl, tar, the installer) keeps a copy of the
    /// lock file until it starts; the lock still goes the moment it's dropped (apps#29).
    #[test]
    fn locks_go_though_a_forked_child_holds_a_copy() {
        let id = format!("test-fork-{}", std::process::id());
        let first = lock(&id).unwrap();
        let busy = lock(&id).err().unwrap();
        assert!(
            busy.starts_with("another Rivet Manager is installing"),
            "{busy}"
        );
        // SAFETY: the child only calls async-signal-safe functions, and never returns here.
        let pid = unsafe { libc::fork() };
        assert!(pid >= 0);
        if pid == 0 {
            unsafe {
                libc::sleep(30);
                libc::_exit(0)
            };
        }
        drop(first);
        let again = lock(&id);
        // SAFETY: the child forked above, waited for so it doesn't linger.
        unsafe {
            libc::kill(pid, libc::SIGKILL);
            libc::waitpid(pid, std::ptr::null_mut(), 0);
        }
        assert!(again.is_ok(), "{:?}", again.err());
    }

    #[test]
    fn missing_libraries_are_named_as_people_install_them() {
        assert_eq!(library_name("libseat.so.1"), "libseat");
        assert_eq!(library_name("libpipewire-0.3.so.0"), "libpipewire-0.3");
        let l = |v: &[&str]| and_list(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(l(&["libseat"]), "libseat");
        assert_eq!(
            l(&["libseat", "libinput", "libgbm"]),
            "libseat, libinput and libgbm"
        );
        // A program with every library it links: only EGL could be missing.
        let sh = std::path::PathBuf::from("/bin/sh");
        assert!(missing_libraries(&sh).iter().all(|m| m.starts_with("EGL")));
    }

    /// A full disk is said as one, whatever language cp said it in and though the installer's
    /// own last line is another, and the room an install needs counts the backup it takes.
    #[test]
    fn a_full_disk_is_seen() {
        let dir = std::env::temp_dir().join(format!("rivet-install-full-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("unpacked/lib")).unwrap();
        std::fs::write(dir.join("unpacked/program"), [0u8; 700]).unwrap();
        std::fs::write(dir.join("unpacked/lib/one.so"), [0u8; 300]).unwrap();
        assert_eq!(folder_size(&dir.join("unpacked")), 1000);
        let last = "Couldn't put rivet-notes in /home/sam/.local/bin.";
        assert!(disk_full(&format!("cp: error writing '/home/sam/.local/bin/.rivet-notes.rivet-new-7': No space left on device\n{last}"), &dir, 0));
        assert!(!disk_full(last, &dir, 0) && !disk_full(last, &dir, 1));
        // In another language, by the room that's left where it was going.
        assert!(disk_full(&format!("cp: Fehler beim Schreiben: Auf dem Gerät ist kein Speicherplatz mehr verfügbar\n{last}"), &dir, u64::MAX));
        assert!(room(&dir, &dir, 1000, 0).is_ok());
        let short = room(&dir, &dir, 1000, u64::MAX / 2).unwrap_err();
        assert!(short.starts_with("there isn't enough free space in"), "{short}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Anything that isn't a compositor has no login-screen step.
    #[test]
    fn only_compositors_go_on_the_login_screen() {
        let notes = catalog::known()
            .into_iter()
            .find(|e| e.id == "notes")
            .unwrap();
        assert!(list_on_login(&notes, &|_| panic!("no stage for an app")).is_ok());
    }

    #[test]
    fn stage_labels() {
        assert_eq!(
            Stage::Downloading {
                got: 2_500_000,
                total: 9_000_000
            }
            .label(),
            "Downloading… 2.5 MB of 9.0 MB"
        );
        assert!(Stage::Checking.fraction() > Stage::Downloading { got: 1, total: 2 }.fraction());
        let r = Stage::Retrying {
            attempt: 2,
            of: 4,
            got: 1,
            total: 2,
        };
        assert!(r.label().contains("2 of 4"));
        assert_eq!(
            r.fraction(),
            Stage::Downloading { got: 1, total: 2 }.fraction()
        );
    }
}
