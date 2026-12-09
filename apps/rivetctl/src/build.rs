//! Building an app from source at a branch, tag or commit, and installing it as
//! `utilities/rivet-dev install` does: the repository's own installer at that commit builds it
//! with cargo, puts the program in ~/.local/bin and adds its launcher entry, and fetches anything
//! it needs beside it (Rivet Reader's pinned PDFium). One clone is kept in the cache folder and
//! reused, with its build folder, so a second build is quicker. What was installed is kept
//! until the new program answers with the version its source says, and put back if it doesn't.
//! The command line and the full-screen list both build through [`build`]; the list follows its
//! output and can stop it with a [`Cancel`].

use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use rivet_install::catalog::{Entry, Kind};
use rivet_install::{install, local, releases};

/// Where the source is kept between builds.
pub fn source_dir() -> PathBuf {
    rivet_xdg::places::cache_home().join("rivetctl/source")
}

/// Where the last build of each app keeps its whole output, for opening after it fails.
pub fn log_path(id: &str) -> PathBuf {
    rivet_xdg::places::cache_home()
        .join("rivetctl/logs")
        .join(format!("{id}.log"))
}

/// What a cancelled build says, after what was installed is put back.
pub const CANCELLED: &str = "the build was cancelled";

/// Stops a build from another thread: the program running then, and every program it started.
#[derive(Clone, Default)]
pub struct Cancel(Arc<Stop>);

#[derive(Default)]
struct Stop {
    asked: AtomicBool,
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

/// `cmd` in a process group of its own, which `cancel` stops, with both its streams to `log` a
/// line at a time. Whether it worked.
fn stream(
    cmd: &mut Command,
    log: &mut dyn FnMut(&str),
    cancel: Option<&Cancel>,
) -> Result<bool, String> {
    use std::os::unix::process::CommandExt;
    let mut child = cmd
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("couldn't start the build: {err}"))?;
    if let Some(c) = cancel {
        c.running(Some(child.id() as i32));
    }
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let readers: Vec<_> = [
        child
            .stdout
            .take()
            .map(|o| Box::new(o) as Box<dyn std::io::Read + Send>),
        child.stderr.take().map(|o| Box::new(o) as _),
    ]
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

fn have(program: &str) -> bool {
    Command::new(program)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
}

/// `git -C DIR ARGS`, its output, or what went wrong.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("couldn't run git: {e}"))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).trim().to_string());
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(err
        .lines()
        .rfind(|l| !l.trim().is_empty())
        .unwrap_or("git failed")
        .trim()
        .to_string())
}

/// "fetch@main" → ("fetch", "main"); no ref is main.
pub fn split(spec: &str) -> (&str, &str) {
    match spec.split_once('@') {
        Some((app, r)) if !r.is_empty() => (app, r),
        Some((app, _)) => (app, "main"),
        None => (spec, "main"),
    }
}

/// The clone, up to date, with `reference` checked out: its commit.
fn checkout(
    dir: &Path,
    reference: &str,
    log: &mut dyn FnMut(&str),
    cancel: Option<&Cancel>,
) -> Result<String, String> {
    if !dir.join(".git").is_dir() {
        let url = format!("https://github.com/{}.git", releases::repo());
        log(&format!("Getting the source from {url}…"));
        if let Some(p) = dir.parent() {
            std::fs::create_dir_all(p)
                .map_err(|e| format!("couldn't make {}: {e}", p.display()))?;
        }
        let mut clone = Command::new("git");
        clone
            .args([
                "clone",
                "--quiet",
                "--filter=blob:none",
                "--no-checkout",
                &url,
            ])
            .arg(dir);
        let ok = match cancel {
            Some(_) => stream(&mut clone, log, cancel)?,
            None => clone
                .stdin(Stdio::null())
                .status()
                .map_err(|e| format!("couldn't run git: {e}"))?
                .success(),
        };
        if !ok {
            let _ = std::fs::remove_dir_all(dir);
            return Err(format!("couldn't get the source from {url}"));
        }
    } else {
        log("Getting the newest source…");
    }
    git(
        dir,
        &[
            "fetch",
            "--quiet",
            "--prune",
            "--force",
            "--tags",
            "origin",
            "+refs/heads/*:refs/remotes/origin/*",
        ],
    )?;
    let resolve = |r: &str| {
        git(
            dir,
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{r}^{{commit}}"),
            ],
        )
        .ok()
    };
    let commit = resolve(&format!("origin/{reference}"))
        .or_else(|| resolve(&format!("refs/tags/{reference}")))
        .or_else(|| resolve(reference))
        .or_else(|| {
            // A commit no branch has any more: ask for it by name.
            git(dir, &["fetch", "--quiet", "origin", reference]).ok()?;
            resolve("FETCH_HEAD")
        })
        .ok_or_else(|| {
            format!(
                "{reference} isn't a branch, tag or commit of {}",
                releases::repo()
            )
        })?;
    git(
        dir,
        &["checkout", "--quiet", "--force", "--detach", &commit],
    )?;
    Ok(commit)
}

/// Build `e` at `reference` and install it. Its output goes to `log` line by line when given,
/// else straight to this terminal. `cancel` stops it, and what was installed is put back. The
/// program's version and the commit when it worked.
pub fn build(
    e: &Entry,
    reference: &str,
    log: Option<&mut dyn FnMut(&str)>,
    cancel: Option<&Cancel>,
) -> Result<(String, String), String> {
    for p in ["git", "cargo"] {
        if !have(p) {
            return Err(match p {
                "cargo" => "building from source needs Rust's cargo: install it from rustup.rs, then try again".into(),
                _ => "building from source needs git: install it, then try again".into(),
            });
        }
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
    let dir = source_dir();
    let mut relay = |s: &str| say(log, s);
    let commit = checkout(&dir, reference, &mut relay, cancel)?;
    if cancel.is_some_and(Cancel::asked) {
        return Err(CANCELLED.into());
    }
    let short = commit.get(..7).unwrap_or(&commit).to_string();
    let want = std::fs::read_to_string(dir.join("apps").join(&e.dist).join("Cargo.toml"))
        .ok()
        .and_then(|t| {
            t.lines()
                .find_map(|l| l.strip_prefix("version = "))
                .and_then(|v| releases::Version::parse(v.trim().trim_matches('"')))
        });
    let keep = rivet_xdg::places::cache_home()
        .join("rivetctl/backup")
        .join(&e.id);
    let _ = std::fs::remove_dir_all(&keep);
    let backup = install::Backup::take(e, &keep)?;
    say(
        log,
        &format!("Building {} from {reference} ({short})…", e.title),
    );
    let mut cmd = Command::new("sh");
    cmd.arg("utilities/rivet-dev")
        .args(["install", &e.id])
        .current_dir(&dir)
        .env("XDG_BIN_HOME", local::bin_home())
        .stdin(Stdio::null());
    let ok = if to_terminal {
        cmd.status()
            .map_err(|err| format!("couldn't start the build: {err}"))?
            .success()
    } else {
        // cargo's progress line, with how many crates of how many, though nobody's terminal
        // is on the other end.
        cmd.env("CARGO_TERM_PROGRESS_WHEN", "always")
            .env("CARGO_TERM_PROGRESS_WIDTH", "100")
            .env("CARGO_TERM_COLOR", "never");
        stream(&mut cmd, log, cancel)?
    };
    let cancelled = cancel.is_some_and(Cancel::asked);
    let bin = local::bin_home().join(&e.bin);
    // A commit from before Rivet Files' program was renamed builds `rivet`.
    let bin = if bin.is_file() {
        bin
    } else {
        local::old_program(e).unwrap_or(bin)
    };
    let checked = if cancelled {
        Err(CANCELLED.to_string())
    } else if !ok {
        Err(format!(
            "{} didn't build from {reference} ({short}); the lines above say why",
            e.title
        ))
    } else {
        match (local::version_of(&bin), want) {
            (None, _) => Err(format!("it built, but {} doesn't start", bin.display())),
            (Some(v), Some(w)) if v != w => Err(format!(
                "it built, but the program says it's {v} rather than {w}"
            )),
            (Some(v), _) => Ok(v),
        }
    };
    // A compositor puts its session's files under the home folder, as its release does, then
    // the login screen lists it.
    let checked = checked.and_then(|v| {
        if e.kind != Kind::Compositor {
            return Ok(v);
        }
        let done = Command::new(&bin)
            .arg("install")
            .stdin(Stdio::null())
            .stdout(if to_terminal {
                Stdio::inherit()
            } else {
                Stdio::null()
            })
            .stderr(if to_terminal {
                Stdio::inherit()
            } else {
                Stdio::null()
            })
            .status();
        match done {
            Ok(s) if s.success() => install::list_on_login(e, &|_| {}).map(|()| v),
            _ => Err(format!(
                "it built, but {} couldn't put the session's files in place",
                e.title
            )),
        }
    });
    let result = match checked {
        Ok(v) => {
            // Rivet Files' old `rivet` goes now that `rivet-files` is in.
            let _ = local::remove_old_program(e);
            Ok((v.to_string(), commit))
        }
        Err(err) => {
            say(log, "Putting back what was installed before…");
            Err(backup.restore(e, err))
        }
    };
    let _ = std::fs::remove_dir_all(&keep);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs() {
        assert_eq!(split("fetch@main"), ("fetch", "main"));
        assert_eq!(
            split("reader@rivet-reader-v0.1.0"),
            ("reader", "rivet-reader-v0.1.0")
        );
        assert_eq!(split("notes"), ("notes", "main"));
        assert_eq!(split("notes@"), ("notes", "main"));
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
        let ok = stream(
            Command::new("sh").args(["-c", "echo started; sleep 30 & wait"]),
            &mut |l| said.push(l.to_string()),
            Some(&cancel),
        )
        .unwrap();
        t.join().unwrap();
        assert!(!ok && cancel.asked());
        assert!(start.elapsed() < std::time::Duration::from_secs(10));
        assert_eq!(said, ["started"]);
    }
}
