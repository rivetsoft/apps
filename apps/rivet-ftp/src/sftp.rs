//! An SFTP server through the system's own `sftp` program, the way Rivet drives `gio`: nothing
//! extra is linked, and your ssh keys, agent, `~/.ssh/config` and known_hosts all apply.
//!
//! One `sftp` process runs in batch mode for the whole session. Each request is written to it
//! as commands followed by `!echo` with a marker; everything up to the marker is that request's
//! output. Commands start with `-` so a failure is reported rather than ending the session.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rivet_connections::Connection;
use rivet_i18n::t;

use crate::listing::Entry;
use crate::session::{OpenError, Secret, Server, join, parent};

const MARK: &str = "@@rivet-ftp-done@@";

/// When ssh runs this program as its askpass helper: print the asked-for secret and exit.
/// Returns false when this isn't an askpass run.
pub fn askpass_main() -> bool {
    if std::env::var_os("RIVET_FTP_ASKPASS").is_none() {
        return false;
    }
    let prompt = std::env::args().nth(1).unwrap_or_default().to_lowercase();
    let answer = if prompt.contains("passphrase") {
        std::env::var("RIVET_FTP_SECRET_KEY").ok()
    } else if prompt.contains("password") {
        std::env::var("RIVET_FTP_SECRET_PW").ok()
    } else if prompt.contains("yes/no") {
        // Host-key questions: new hosts are accepted by ssh itself (accept-new); anything else is a no.
        Some("no".into())
    } else {
        None
    };
    match answer {
        Some(a) => {
            println!("{a}");
            std::process::exit(0)
        }
        None => std::process::exit(1),
    }
}

/// How often a session looks whether it was stopped.
const STEP: Duration = Duration::from_millis(100);

/// Start `sftp` and log in; the server and its starting folder. Setting `stop` ends `sftp`
/// (and the ssh under it) at once, even mid-copy, leaving the part that got there.
pub fn open(conn: &Connection, secret: Option<&Secret>, speed_limit_kbit: u32, stop: Arc<AtomicBool>) -> Result<(Box<dyn Server>, String), OpenError> {
    // The demo server's folder stands for the server's "/" (paths never leave it).
    let root = std::env::var("RIVET_FTP_DEMO_SERVER").ok().filter(|d| Path::new(d).is_dir()).map(|d| d.trim_end_matches('/').to_string());
    // The demo server's files belong to whoever runs it; show the connection's user instead.
    let demo_user = root.as_ref().map(|_| conn.user.clone().unwrap_or_else(|| "me".into()));
    let mut proc = Proc::start(conn, secret, speed_limit_kbit, stop).map_err(OpenError::Failed)?;
    let home = match proc.run(&["pwd".into()]) {
        Ok(out) => out.iter().find_map(|l| l.strip_prefix("Remote working directory: ").map(str::to_string)).unwrap_or_else(|| "/".into()),
        Err(e) => {
            return Err(match e.strip_prefix(AUTH) {
                Some(why) => OpenError::Auth(why.to_string()),
                None => OpenError::Failed(e),
            });
        }
    };
    let server = Sftp { proc, root, demo_user };
    let home = server.own_path(home);
    Ok((Box::new(server), home))
}

struct Sftp {
    proc: Proc,
    root: Option<String>,
    demo_user: Option<String>,
}

impl Sftp {
    fn to_server(&self, p: &str) -> String {
        match &self.root {
            Some(r) => format!("{r}{}", if p.starts_with('/') { p.to_string() } else { format!("/{p}") }),
            None => p.to_string(),
        }
    }

    fn own_path(&self, p: String) -> String {
        match &self.root {
            Some(r) => match p.strip_prefix(r.as_str()) {
                Some("") => "/".to_string(),
                Some(rest) => rest.to_string(),
                None => "/".to_string(),
            },
            None => p,
        }
    }

    /// A copy can carry on: one file, part of which is already where it's going (`have` bytes
    /// of `want`).
    fn can_resume(have: Option<u64>, want: Option<u64>) -> bool {
        matches!((have, want), (Some(h), Some(w)) if h > 0 && h < w)
    }

    fn remote_size(&mut self, p: &str) -> Option<u64> {
        self.proc.stat(p).ok().flatten().map(|e| e.size)
    }

    fn own(&self, e: &mut Entry) {
        if let Some(u) = &self.demo_user {
            e.owner = u.clone();
            e.group = u.clone();
        }
    }
}

impl Server for Sftp {
    fn list(&mut self, path: &str) -> Result<Vec<Entry>, String> {
        let p = self.to_server(path);
        let mut entries = self.proc.list(&p)?;
        for e in &mut entries {
            self.own(e);
        }
        Ok(entries)
    }

    fn mkdir(&mut self, path: &str) -> Result<(), String> {
        let p = self.to_server(path);
        self.proc.simple(&format!("-mkdir {}", q(&p)))
    }

    fn rename(&mut self, from: &str, to: &str) -> Result<(), String> {
        let (a, b) = (self.to_server(from), self.to_server(to));
        self.proc.simple(&format!("-rename {} {}", q(&a), q(&b)))
    }

    fn remove(&mut self, path: &str, dir: bool) -> Result<(), String> {
        let p = self.to_server(path);
        self.proc.remove(&p, dir)
    }

    // A file carries on (`-a`) only when part of it is there and smaller than the whole;
    // anything else, and folders, are sent whole.
    fn get(&mut self, remote: &str, local: &Path, dir: bool, resume: bool, started: &mut dyn FnMut(u64)) -> Result<(), String> {
        let p = self.to_server(remote);
        let have = std::fs::metadata(local).ok().map(|m| m.len());
        let resume = resume && !dir && Self::can_resume(have, self.remote_size(&p));
        let flag = if dir {
            " -r"
        } else if resume {
            " -a"
        } else {
            ""
        };
        let there = have.filter(|_| resume).unwrap_or(0);
        self.proc.copy(&format!("-get{flag} -p {} {}", q(&p), q(&local.to_string_lossy())), &mut || started(there))
    }

    fn put(&mut self, local: &Path, remote: &str, dir: bool, resume: bool, started: &mut dyn FnMut(u64)) -> Result<(), String> {
        let p = self.to_server(remote);
        let have = if resume && !dir { self.remote_size(&p) } else { None };
        let resume = Self::can_resume(have, std::fs::metadata(local).ok().map(|m| m.len()));
        let flag = if dir {
            " -r"
        } else if resume {
            " -a"
        } else {
            ""
        };
        let there = have.filter(|_| resume).unwrap_or(0);
        self.proc.copy(&format!("-put{flag} -p {} {}", q(&local.to_string_lossy()), q(&p)), &mut || started(there))
    }

    fn stat(&mut self, path: &str) -> Result<Option<Entry>, String> {
        let p = self.to_server(path);
        let mut e = self.proc.stat(&p)?;
        if let Some(e) = e.as_mut() {
            self.own(e);
        }
        Ok(e)
    }

    fn chmod(&mut self, path: &str, mode: u32, recursive: bool) -> Result<(), String> {
        let p = self.to_server(path);
        self.proc.chmod(&p, mode, recursive)
    }

    fn dead(&mut self) -> bool {
        self.proc.dead()
    }

    fn quit(self: Box<Self>) {
        self.proc.quit();
    }
}

struct Proc {
    /// Shared with the thread that ends it when the session is stopped.
    child: Arc<Mutex<Child>>,
    stdin: ChildStdin,
    out: BufReader<std::io::PipeReader>,
    /// Set once this is over, so that thread stops looking.
    done: Arc<AtomicBool>,
}

impl Drop for Proc {
    fn drop(&mut self) {
        self.done.store(true, Ordering::Relaxed);
    }
}

impl Proc {
    fn start(conn: &Connection, secret: Option<&Secret>, speed_limit_kbit: u32, stop: Arc<AtomicBool>) -> Result<Proc, String> {
        // Log in without a remote folder; folders are always given in full.
        let mut c = conn.clone();
        c.remote = None;
        // Without a secret nothing may be asked (BatchMode); with one, ssh asks this program.
        let batch = if secret.is_some() { "BatchMode=no" } else { "BatchMode=yes" };
        // BatchMode goes before -b: sftp's -b adds "BatchMode yes" of its own, and ssh keeps the
        // first value it's given.
        let mut args: Vec<String> = vec!["-o".into(), batch.into(), "-b".into(), "-".into(), "-o".into(), "ConnectTimeout=15".into(), "-o".into(), "ServerAliveInterval=20".into()];
        if secret.is_some() {
            args.extend(["-o".into(), "NumberOfPasswordPrompts=1".into()]);
        }
        // A new server is trusted the first time (like ssh's accept-new); a changed key is refused.
        args.extend(["-o".into(), "StrictHostKeyChecking=accept-new".into()]);
        // Test hook: extra ssh options, e.g. a throwaway known_hosts file.
        if let Ok(extra) = std::env::var("RIVET_FTP_SSH_ARGS") {
            args.extend(extra.split_whitespace().map(str::to_string));
        }
        args.extend(speed_limit_args(speed_limit_kbit));
        args.extend(c.sftp_args()?);
        // Checks and documentation pictures: RIVET_FTP_DEMO_SERVER=FOLDER talks to the local
        // sftp-server program directly (no ssh, no network), starting in FOLDER.
        let demo = std::env::var("RIVET_FTP_DEMO_SERVER").ok().filter(|d| std::path::Path::new(d).is_dir());
        if demo.is_some() {
            let server = ["/usr/libexec/openssh/sftp-server", "/usr/lib/openssh/sftp-server", "/usr/lib/ssh/sftp-server", "/usr/libexec/sftp-server"].into_iter().find(|p| std::path::Path::new(p).exists()).ok_or("no sftp-server program for the demo server")?;
            args = vec!["-b".into(), "-".into()];
            args.extend(speed_limit_args(speed_limit_kbit));
            args.extend(["-D".into(), server.into()]);
        }
        let (reader, writer) = std::io::pipe().map_err(|e| e.to_string())?;
        let mut cmd = Command::new("sftp");
        if let Some(d) = &demo {
            cmd.current_dir(d);
        }
        // A group of its own, so stopping ends ssh too, which holds the connection.
        cmd.process_group(0);
        cmd.args(&args).stdin(Stdio::piped()).stdout(writer.try_clone().map_err(|e| e.to_string())?).stderr(writer);
        if let Some(sec) = secret {
            let me = std::env::current_exe().map_err(|e| e.to_string())?;
            // A rebuilt program shows as "… (deleted)"; the file at that path is the new one.
            let me = PathBuf::from(me.to_string_lossy().trim_end_matches(" (deleted)").to_string());
            cmd.env("SSH_ASKPASS", me).env("SSH_ASKPASS_REQUIRE", "force").env("RIVET_FTP_ASKPASS", "1");
            if let Some(pw) = &sec.password {
                cmd.env("RIVET_FTP_SECRET_PW", pw);
            }
            if let Some(pp) = &sec.passphrase {
                cmd.env("RIVET_FTP_SECRET_KEY", pp);
            }
        }
        let mut child = cmd.spawn().map_err(|e| t!("sftp-cant-start", error = e.to_string()))?;
        drop(cmd); // closes our copies of the write end, so a dead sftp ends the reads
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let child = Arc::new(Mutex::new(child));
        let done = Arc::new(AtomicBool::new(false));
        let (watched, finished) = (child.clone(), done.clone());
        std::thread::spawn(move || {
            while !finished.load(Ordering::Relaxed) {
                if stop.load(Ordering::Relaxed) {
                    let mut c = watched.lock().unwrap_or_else(|e| e.into_inner());
                    // Only while it hasn't been waited for, so its group can't be someone else's.
                    if matches!(c.try_wait(), Ok(None)) {
                        // SAFETY: kill(2) with a negative pid signals that process group.
                        unsafe { libc::kill(-(c.id() as libc::pid_t), libc::SIGKILL) };
                    }
                    return;
                }
                std::thread::sleep(STEP);
            }
        });
        Ok(Proc { child, stdin, out: BufReader::new(reader), done })
    }

    fn dead(&mut self) -> bool {
        !matches!(self.child.lock().unwrap_or_else(|e| e.into_inner()).try_wait(), Ok(None))
    }

    /// Run commands; their output lines (without the echoed commands).
    fn run(&mut self, cmds: &[String]) -> Result<Vec<String>, String> {
        self.run_seeing(cmds, &mut |_| {})
    }

    /// The same, showing `seen` each line as it comes, echoed commands included.
    fn run_seeing(&mut self, cmds: &[String], seen: &mut dyn FnMut(&str)) -> Result<Vec<String>, String> {
        let mut script = String::new();
        for c in cmds {
            one_line(c)?;
            script.push_str(c);
            script.push('\n');
        }
        script.push_str(&format!("!echo {MARK}\n"));
        self.stdin.write_all(script.as_bytes()).and_then(|_| self.stdin.flush()).map_err(|_| self.ended(Vec::new()))?;
        let mut lines = Vec::new();
        let mut line = String::new();
        loop {
            line.clear();
            match self.out.read_line(&mut line) {
                Ok(0) | Err(_) => return Err(self.ended(lines)),
                Ok(_) => {}
            }
            let l = line.trim_end_matches(['\n', '\r']);
            if l == MARK {
                return Ok(lines);
            }
            seen(l);
            if l.starts_with("sftp> ") || l.starts_with("Warning: Permanently added") {
                continue;
            }
            lines.push(l.to_string());
        }
    }

    /// The session ended: say why, in words.
    fn ended(&mut self, lines: Vec<String>) -> String {
        let _ = self.child.lock().unwrap_or_else(|e| e.into_inner()).wait();
        let text = lines.join("\n");
        if text.contains("Permission denied") {
            format!("{AUTH}{}", t!("sftp-refused-login"))
        } else if text.contains("Host key verification failed") || text.contains("REMOTE HOST IDENTIFICATION HAS CHANGED") {
            t!("sftp-host-changed").into()
        } else if text.contains("Could not resolve hostname") {
            t!("sftp-no-server").into()
        } else if text.contains("Connection refused") {
            t!("sftp-refused").into()
        } else if text.contains("timed out") {
            t!("sftp-timed-out").into()
        } else if text.trim().is_empty() {
            t!("sftp-closed").into()
        } else {
            text.lines().rfind(|l| !l.trim().is_empty()).unwrap_or(t!("sftp-closed")).to_string()
        }
    }

    /// A command whose only output, if any, is an error (or progress words we ignore).
    fn simple(&mut self, cmd: &str) -> Result<(), String> {
        self.copy(cmd, &mut || {})
    }

    /// The same for a copy: `started` is called when sftp takes it up. Batch mode says nothing
    /// more, but sftp echoes each command as it begins it (line by line, so straight away).
    fn copy(&mut self, cmd: &str, started: &mut dyn FnMut()) -> Result<(), String> {
        let out = self.run_seeing(&[cmd.to_string()], &mut |l| {
            if l.starts_with("sftp> -get") || l.starts_with("sftp> -put") {
                started();
            }
        })?;
        let errors: Vec<&String> = out.iter().filter(|l| !l.trim().is_empty()).filter(|l| !["Fetching ", "Uploading ", "Entering ", "Retrieving ", "Removing ", "Renaming "].iter().any(|p| l.starts_with(p))).collect();
        if errors.is_empty() { Ok(()) } else { Err(errors.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n")) }
    }

    fn list(&mut self, path: &str) -> Result<Vec<Entry>, String> {
        let out = self.run(&[format!("-ls -la {}", q(path))])?;
        let mut entries = Vec::new();
        let mut errors = Vec::new();
        let mut saw_self = false;
        for l in &out {
            match crate::listing::parse_ls_line(l, path) {
                Some(e) if e.name == "." || e.name == ".." => saw_self = true,
                Some(e) => entries.push(e),
                None if !l.trim().is_empty() => errors.push(l.clone()),
                None => {}
            }
        }
        if entries.is_empty() && !saw_self && !errors.is_empty() {
            return Err(errors.join("\n"));
        }
        Ok(entries)
    }

    /// Permissions for a file, or a folder and everything in it. Inside a folder, sub-folders
    /// also get "open" (x) wherever they can be read, so they stay usable.
    fn chmod(&mut self, path: &str, mode: u32, recursive: bool) -> Result<(), String> {
        if !recursive {
            return self.simple(&format!("-chmod {mode:o} {}", q(path)));
        }
        let dir_mode = mode | ((mode & 0o444) >> 2);
        self.simple(&format!("-chmod {dir_mode:o} {}", q(path)))?;
        for e in self.list(path)? {
            let child = join(path, &e.name);
            if e.is_dir && !e.is_link {
                self.chmod(&child, mode, true)?;
            } else if !e.is_link {
                self.simple(&format!("-chmod {mode:o} {}", q(&child)))?;
            }
        }
        Ok(())
    }

    /// One file: listed on its own, so its size and date are fresh.
    fn stat(&mut self, path: &str) -> Result<Option<Entry>, String> {
        let out = self.run(&[format!("-ls -la {}", q(path))])?;
        let dir = parent(path);
        let name = path.rsplit('/').next().unwrap_or(path);
        if let Some(e) = out.iter().filter_map(|l| crate::listing::parse_ls_line(l, &dir)).find(|e| e.name == name) {
            return Ok(Some(e));
        }
        if out.iter().any(|l| l.contains("not found")) {
            return Ok(None);
        }
        Err(out.iter().find(|l| !l.trim().is_empty()).cloned().unwrap_or_else(|| t!("sftp-no-details").into()))
    }

    /// sftp has no recursive delete: empty a folder first, deepest first.
    fn remove(&mut self, path: &str, dir: bool) -> Result<(), String> {
        if !dir {
            return self.simple(&format!("-rm {}", q(path)));
        }
        for e in self.list(path)? {
            let child = join(path, &e.name);
            self.remove(&child, e.is_dir && !e.is_link)?;
        }
        self.simple(&format!("-rmdir {}", q(path)))
    }

    fn quit(mut self) {
        let _ = self.stdin.write_all(b"bye\n");
        let _ = self.child.lock().unwrap_or_else(|e| e.into_inner()).wait();
    }
}

/// The `sftp -l` argument for a speed limit in Kbit/s; none when the limit is off (0).
fn speed_limit_args(speed_limit_kbit: u32) -> Vec<String> {
    if speed_limit_kbit == 0 { Vec::new() } else { vec!["-l".into(), speed_limit_kbit.to_string()] }
}

/// Marks a refused login in an error message (turned into `Reply::AuthFailed`).
const AUTH: &str = "\u{1}auth:";

/// sftp reads a command a line at a time, and no escape puts a line break inside a name: one
/// would end the command there and leave the rest to be read as the next. Such a command is
/// never sent.
fn one_line(cmd: &str) -> Result<(), String> {
    if cmd.contains(['\n', '\r']) { Err(t!("sftp-name-newline").into()) } else { Ok(()) }
}

/// A path as one sftp argument: every character that sftp would treat as a separator, quote or
/// pattern is escaped, so names such as `odd name [1].txt` are taken literally.
fn q(p: &str) -> String {
    let mut s = String::with_capacity(p.len() + 8);
    for ch in p.chars() {
        if !(ch.is_alphanumeric() || "/._-+,:@%=~".contains(ch)) {
            s.push('\\');
        }
        s.push(ch);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name with a line break in it (a file can have one) is refused before sftp sees it:
    /// what follows the break would be a command of its own.
    #[test]
    fn a_name_with_a_line_break_is_never_sent() {
        let put = |name: &str| format!("-put -p {} {}", q(&format!("/home/sam/{name}")), q(&format!("/srv/{name}")));
        assert!(one_line(&put("odd name [1].txt")).is_ok());
        assert!(one_line(&put("notes\n-rm -r important")).is_err());
        assert!(one_line(&put("notes\r.txt")).is_err());
    }

    #[test]
    fn speed_limit_arguments() {
        assert_eq!(speed_limit_args(0), Vec::<String>::new());
        assert_eq!(speed_limit_args(512), vec!["-l".to_string(), "512".to_string()]);
    }

    /// Stopping (the window disconnecting) ends an upload within moments, leaves the part that
    /// got there, and sending it again carries on from there. Downloads carry on too.
    #[test]
    fn a_stopped_upload_ends_quickly_and_resumes() {
        if !["/usr/libexec/openssh/sftp-server", "/usr/lib/openssh/sftp-server", "/usr/lib/ssh/sftp-server", "/usr/libexec/sftp-server"].iter().any(|p| Path::new(p).exists()) {
            return;
        }
        let dir = std::env::temp_dir().join(format!("rivet-ftp-sftp-stop-{}", std::process::id()));
        let (srv, local) = (dir.join("srv"), dir.join("local"));
        std::fs::create_dir_all(&srv).unwrap();
        std::fs::create_dir_all(&local).unwrap();
        let data: Vec<u8> = (0..6_000_000usize).map(|i| (i * 31 + i / 7) as u8).collect();
        std::fs::write(local.join("big"), &data).unwrap();
        // SAFETY: no other test in this program reads or writes this variable.
        unsafe { std::env::set_var("RIVET_FTP_DEMO_SERVER", &srv) };
        let conn = Connection::from_url("demo", "sftp://me@localhost").unwrap();
        let login = |kbit, stop| match open(&conn, None, kbit, stop) {
            Ok((s, _)) => s,
            Err(e) => panic!("{e:?}"),
        };
        // 8000 Kbit/s: about 6 seconds for the whole file.
        let stop = Arc::new(AtomicBool::new(false));
        let mut sftp = login(8000, stop.clone());
        let stopper = stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1500));
            stopper.store(true, Ordering::Relaxed);
        });
        let began = std::time::Instant::now();
        let mut started = false;
        assert!(sftp.put(&local.join("big"), "/big", false, false, &mut |_| started = true).is_err());
        assert!(began.elapsed() < Duration::from_secs(4), "took {:?}", began.elapsed());
        assert!(started, "sftp said it was sending");
        assert!(sftp.dead());
        let part = std::fs::metadata(srv.join("big")).unwrap().len();
        assert!(part > 0 && part < data.len() as u64, "{part}");
        // A marked first byte shows the part that was there is kept, not sent again.
        let marked = |p: &Path| {
            let mut b = std::fs::read(p).unwrap();
            b[0] ^= 0xff;
            std::fs::write(p, &b).unwrap();
        };
        let carried_on = |b: Vec<u8>| b.len() == data.len() && b[0] == data[0] ^ 0xff && b[1..] == data[1..];
        marked(&srv.join("big"));
        let mut again = login(0, Arc::new(AtomicBool::new(false)));
        let mut there = 0;
        again.put(&local.join("big"), "/big", false, true, &mut |n| there = n).unwrap();
        assert_eq!(there, part, "a resumed upload says what was already there");
        assert!(carried_on(std::fs::read(srv.join("big")).unwrap()), "the upload carried on");
        std::fs::write(local.join("big"), &data[..1_000_000]).unwrap();
        marked(&local.join("big"));
        again.get("/big", &local.join("big"), false, true, &mut |n| there = n).unwrap();
        assert_eq!(there, 1_000_000, "and so does a resumed download");
        assert!(carried_on(std::fs::read(local.join("big")).unwrap()), "the download carried on");
        // Without resume, a file is sent whole.
        marked(&local.join("big"));
        again.get("/big", &local.join("big"), false, false, &mut |_| {}).unwrap();
        assert_eq!(std::fs::read(local.join("big")).unwrap(), std::fs::read(srv.join("big")).unwrap());
        again.quit();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn quoting() {
        assert_eq!(q("/srv/odd name [1].txt"), r"/srv/odd\ name\ \[1\].txt");
        assert_eq!(q("it's \"x\""), r#"it\'s\ \"x\""#);
    }
}
