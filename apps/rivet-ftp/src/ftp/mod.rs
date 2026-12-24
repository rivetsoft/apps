//! FTP and FTPS (explicit with `AUTH TLS`, or implicit): the `Server` a session talks to when
//! the connection isn't SFTP. Transfers are binary, and data connections are passive unless the
//! connection asks for active.

mod control;
mod listing;
mod net;

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

use rivet_connections::{Connection, Protocol};
use rivet_i18n::t;

use self::control::Control;
use crate::listing::Entry;
use crate::session::{OpenError, Secret, Server, join, parent};

/// How long a download's read waits before looking whether it was stopped.
const STEP: Duration = Duration::from_secs(1);

/// How long a transfer may go without a byte before it counts as lost.
const STALLED: Duration = Duration::from_secs(90);

/// How deep a folder is followed, so a server can't keep a copy or delete going forever.
const DEEPEST: usize = 64;

/// Log in; the server and its starting folder.
pub fn open(conn: &Connection, secret: Option<&Secret>, speed_limit_kbit: u32, stop: Arc<AtomicBool>) -> Result<(Box<dyn Server>, String), OpenError> {
    let trusted = (conn.protocol == Protocol::Ftps).then(|| rivet_connections::certs::KnownCerts::load().get(&conn.host, conn.port()).map(str::to_string)).flatten();
    let mut ftp = Ftp::login(conn.clone(), secret.and_then(|s| s.password.clone()), speed_limit_kbit, stop, trusted)?;
    let home = ftp.home().map_err(OpenError::Failed)?;
    Ok((Box::new(ftp), home))
}

struct Ftp {
    control: Control,
    conn: Connection,
    password: Option<String>,
    speed_limit_kbit: u32,
    stop: Arc<AtomicBool>,
    /// The certificate the person chose to trust for this server, when no authority vouches for it.
    trusted: Option<String>,
    /// What the server offers (`FEAT`).
    mlst: bool,
    mfmt: bool,
    /// The connection was lost and couldn't be made again.
    gone: bool,
}

/// What a transfer's copy loop needs.
struct Pace {
    limit: u64,
    stop: Arc<AtomicBool>,
}

/// A copy that failed, and on which side.
enum CopyError {
    Read(std::io::Error),
    Write(std::io::Error),
    Stopped,
}

impl Pace {
    /// Copy until the reader ends, no faster than the speed limit; how many bytes went.
    fn copy(&self, from: &mut dyn Read, to: &mut dyn Write) -> (u64, Result<(), CopyError>) {
        let rate = self.limit * 1000 / 8;
        let mut buf = vec![0; if rate == 0 { 64 * 1024 } else { (rate / 10).clamp(512, 64 * 1024) as usize }];
        let start = Instant::now();
        let mut total = 0;
        let mut quiet_since = Instant::now();
        loop {
            if self.stop.load(Ordering::Relaxed) {
                return (total, Err(CopyError::Stopped));
            }
            let n = match from.read(&mut buf) {
                Ok(0) => return (total, Ok(())),
                Ok(n) => n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) && quiet_since.elapsed() < STALLED => continue,
                Err(e) => return (total, Err(CopyError::Read(e))),
            };
            quiet_since = Instant::now();
            if let Err(e) = to.write_all(&buf[..n]) {
                return (total, Err(CopyError::Write(e)));
            }
            total += n as u64;
            if rate > 0 {
                let due = Duration::from_secs_f64(total as f64 / rate as f64);
                if let Some(wait) = due.checked_sub(start.elapsed()) {
                    std::thread::sleep(wait);
                }
            }
        }
    }
}

fn local_error(path: &Path, e: std::io::Error) -> String {
    format!("{}: {e}", path.display())
}

impl Ftp {
    fn login(conn: Connection, password: Option<String>, speed_limit_kbit: u32, stop: Arc<AtomicBool>, trusted: Option<String>) -> Result<Ftp, OpenError> {
        use OpenError::Failed;
        let mut control = Control::connect(&conn.host, conn.port()).map_err(Failed)?;
        control.active = conn.active;
        control.trusted = trusted.clone();
        let tls = conn.protocol == Protocol::Ftps;
        // A certificate no authority vouches for is the person's to trust or not.
        let start_tls = |control: &mut Control| {
            control.start_tls().map_err(|e| match control.refused_certificate() {
                Some(seen) => OpenError::Certificate(seen, trusted.clone()),
                None => Failed(e),
            })
        };
        if tls && conn.implicit {
            start_tls(&mut control)?;
        }
        let mut hello = control.reply().map_err(Failed)?;
        while hello.code == 120 {
            hello = control.reply().map_err(Failed)?;
        }
        if !hello.ok() {
            return Err(Failed(hello.error()));
        }
        if tls && !conn.implicit {
            let r = control.command("AUTH TLS").map_err(Failed)?;
            if r.code != 234 {
                return Err(Failed(t!("ftp-no-tls", error = r.error())));
            }
            start_tls(&mut control)?;
        }
        // With no user name, the anonymous login and the address it conventionally sends.
        let user = conn.user.clone().unwrap_or_else(|| "anonymous".into());
        let mut r = control.command(&format!("USER {user}")).map_err(Failed)?;
        if r.code == 331 {
            let pass = match &password {
                Some(p) => p.clone(),
                None if conn.user.is_none() => "anonymous@".into(),
                None => return Err(OpenError::Auth(t!("ftp-wants-password").into())),
            };
            r = control.command(&format!("PASS {pass}")).map_err(Failed)?;
        }
        match r.code {
            230 | 202 | 232 => {}
            430 | 530 => return Err(OpenError::Auth(t!("ftp-refused-login", error = r.error()))),
            _ => return Err(Failed(r.error())),
        }
        // Never fall back to sending files in the clear on a connection that asked for TLS.
        if tls {
            control.expect("PBSZ 0").and_then(|_| control.expect("PROT P")).map_err(|e| Failed(t!("ftp-no-tls", error = e)))?;
            control.protect_data();
        }
        let feat = control.command("FEAT").map_err(Failed)?;
        let has = |name: &str| feat.code == 211 && feat.lines.iter().any(|l| l.split_whitespace().next().is_some_and(|w| w.eq_ignore_ascii_case(name)));
        let (mlst, mfmt) = (has("MLST"), has("MFMT"));
        if has("UTF8") {
            control.utf8 = true;
            control.command("OPTS UTF8 ON").map_err(Failed)?;
        }
        control.expect("TYPE I").map_err(Failed)?;
        Ok(Ftp { control, conn, password, speed_limit_kbit, stop, trusted, mlst, mfmt, gone: false })
    }

    fn home(&mut self) -> Result<String, String> {
        let r = self.control.command("PWD")?;
        Ok(if r.code == 257 { quoted(&r.lines.join(" ")) } else { None }.unwrap_or_else(|| "/".into()))
    }

    /// Servers drop connections that sit idle, or a transfer may have broken this one: log in
    /// again before the next request.
    fn ready(&mut self) -> Result<(), String> {
        // Requests still queued when the window disconnects must not start: a download would
        // empty the local file before stopping.
        if self.stop.load(Ordering::Relaxed) {
            return Err(t!("job-disconnected").into());
        }
        if !self.control.broken {
            return Ok(());
        }
        match Ftp::login(self.conn.clone(), self.password.clone(), self.speed_limit_kbit, self.stop.clone(), self.trusted.clone()) {
            Ok(new) => {
                *self = new;
                Ok(())
            }
            Err(OpenError::Auth(e) | OpenError::Failed(e)) => {
                self.gone = true;
                Err(e)
            }
            // The certificate changed between two logins of one session.
            Err(OpenError::Certificate(..)) => {
                self.gone = true;
                Err(t!("ftp-tls-untrusted", error = "the certificate changed"))
            }
        }
    }

    fn pace(&self) -> Pace {
        Pace { limit: u64::from(self.speed_limit_kbit), stop: self.stop.clone() }
    }

    /// The bytes a command sends back on a data connection (a listing).
    fn fetch(&mut self, command: &str) -> Result<Vec<u8>, String> {
        const MOST: u64 = 32 * 1024 * 1024;
        let data = self.control.data(command, 0)?;
        let mut bytes = Vec::new();
        // A server that ends without TLS's goodbye still has to confirm on the control connection.
        let read = data.take(MOST).read_to_end(&mut bytes);
        match read {
            Err(e) if e.kind() != std::io::ErrorKind::UnexpectedEof => {
                self.control.broken = true;
                return Err(t!("ftp-data", error = e.to_string()));
            }
            _ => {}
        }
        self.control.done()?;
        Ok(bytes)
    }

    fn entries(&mut self, path: &str) -> Result<Vec<Entry>, String> {
        if self.mlst {
            match self.fetch(&format!("MLSD {path}")) {
                Ok(bytes) => return Ok(self.parse(&bytes, listing::parse_mlsd)),
                // Offered in FEAT but not understood after all (500 to 504): LIST from now on.
                Err(e) if !self.control.broken && e.starts_with("50") => self.mlst = false,
                Err(e) => return Err(e),
            }
        }
        // Listing the folder we're in keeps spaces and dashes in its path out of LIST's way.
        self.control.expect(&format!("CWD {path}"))?;
        // -a shows hidden files where the server takes it; some read it as a file's name.
        let bytes = match self.fetch("LIST -a") {
            Ok(b) if !b.is_empty() => b,
            // A new connection wouldn't be in this folder any more.
            Err(e) if self.control.broken => return Err(e),
            _ => self.fetch("LIST")?,
        };
        Ok(self.parse(&bytes, listing::parse_list))
    }

    fn parse(&mut self, bytes: &[u8], parse: fn(&str) -> Option<Entry>) -> Vec<Entry> {
        bytes.split(|&b| b == b'\n').filter_map(|l| parse(&self.control.decode(l.strip_suffix(b"\r").unwrap_or(l)))).collect()
    }

    fn size(&mut self, path: &str) -> Result<Option<u64>, String> {
        let r = self.control.command(&format!("SIZE {path}"))?;
        Ok((r.code == 213).then(|| r.lines.first().and_then(|l| l.trim().parse().ok())).flatten())
    }

    fn modified(&mut self, path: &str) -> Result<Option<i64>, String> {
        let r = self.control.command(&format!("MDTM {path}"))?;
        Ok((r.code == 213).then(|| r.lines.first().and_then(|l| listing::utc_time(l.trim()))).flatten())
    }

    fn get_file(&mut self, remote: &str, local: &Path, resume: bool, started: &mut dyn FnMut(u64)) -> Result<(), String> {
        self.ready()?;
        let size = self.size(remote)?;
        let have = std::fs::metadata(local).map(|m| m.len()).unwrap_or(0);
        let from = if resume && size.is_some_and(|s| have < s) { have } else { 0 };
        let time = self.modified(remote)?;
        let data = self.control.data(&format!("RETR {remote}"), from)?;
        // Only now, with the server sending, is the local file touched.
        let mut file = match OpenOptions::new().write(true).create(true).truncate(from == 0).open(local).and_then(|mut f| f.seek(SeekFrom::Start(from)).map(|_| f)) {
            Ok(f) => f,
            Err(e) => {
                self.control.broken = true;
                return Err(local_error(local, e));
            }
        };
        started(from);
        let mut data = data;
        // Short reads, so a stop is noticed within a second even while the server is quiet.
        let _ = data.tcp().set_read_timeout(Some(STEP));
        let (count, copied) = self.pace().copy(&mut data, &mut file);
        let unclean = match copied {
            Ok(()) => false,
            // No TLS goodbye: accepted only if every byte is here.
            Err(CopyError::Read(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => true,
            Err(e) => {
                self.control.broken = true;
                return Err(match e {
                    CopyError::Read(e) => t!("ftp-data", error = e.to_string()),
                    CopyError::Write(e) => local_error(local, e),
                    CopyError::Stopped => t!("job-disconnected").into(),
                });
            }
        };
        drop(data);
        self.control.done()?;
        let got = from + count;
        match size {
            Some(s) if got != s => return Err(t!("ftp-short", got = got.to_string(), total = s.to_string())),
            None if unclean => return Err(t!("ftp-data", error = "TLS connection cut off")),
            _ => {}
        }
        if let Some(t) = time.and_then(|t| u64::try_from(t).ok()) {
            let _ = file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(t));
        }
        Ok(())
    }

    fn put_file(&mut self, local: &Path, remote: &str, resume: bool, started: &mut dyn FnMut(u64)) -> Result<(), String> {
        self.ready()?;
        let mut file = File::open(local).map_err(|e| local_error(local, e))?;
        let meta = file.metadata().map_err(|e| local_error(local, e))?;
        let from = match resume {
            true => self.size(remote)?.filter(|&s| s < meta.len()).unwrap_or(0),
            false => 0,
        };
        file.seek(SeekFrom::Start(from)).map_err(|e| local_error(local, e))?;
        let verb = if from > 0 { "APPE" } else { "STOR" };
        let mut data = self.control.data(&format!("{verb} {remote}"), 0)?;
        started(from);
        let (count, copied) = self.pace().copy(&mut file, &mut data);
        if let Err(e) = copied {
            self.control.broken = true;
            return Err(match e {
                CopyError::Read(e) => local_error(local, e),
                CopyError::Write(e) => t!("ftp-data", error = e.to_string()),
                CopyError::Stopped => t!("job-disconnected").into(),
            });
        }
        if let Err(e) = data.finish() {
            self.control.broken = true;
            return Err(t!("ftp-data", error = e.to_string()));
        }
        self.control.done()?;
        if let Some(s) = self.size(remote)?
            && s != from + count
        {
            return Err(t!("ftp-short", got = s.to_string(), total = (from + count).to_string()));
        }
        // Keep the file's date, so both sides compare as the same file.
        if self.mfmt
            && let Ok(t) = meta.modified()
        {
            let when = chrono::DateTime::<chrono::Utc>::from(t).format("%Y%m%d%H%M%S"); // check-app: allow (MFMT's wire format)
            self.control.command(&format!("MFMT {when} {remote}"))?;
        }
        Ok(())
    }

    fn get_tree(&mut self, remote: &str, local: &Path, depth: usize, failed: &mut Vec<String>) -> Result<(), String> {
        if depth > DEEPEST {
            return Err(t!("ftp-too-deep").into());
        }
        std::fs::create_dir_all(local).map_err(|e| local_error(local, e))?;
        self.ready()?;
        for e in self.entries(remote)? {
            if self.stop.load(Ordering::Relaxed) {
                return Err(t!("job-disconnected").into());
            }
            let (from, to) = (join(remote, &e.name), local.join(&e.name));
            let result = if e.is_dir && !e.is_link { self.get_tree(&from, &to, depth + 1, failed) } else { self.get_file(&from, &to, false, &mut |_| {}) };
            if let Err(error) = result {
                failed.push(error);
            }
        }
        Ok(())
    }

    fn put_tree(&mut self, local: &Path, remote: &str, depth: usize, failed: &mut Vec<String>) -> Result<(), String> {
        if depth > DEEPEST {
            return Err(t!("ftp-too-deep").into());
        }
        self.ready()?;
        // It may be there already; if it really can't be made, the files inside say so.
        let made = self.control.command(&format!("MKD {remote}"))?;
        if !made.ok() && !self.control.command(&format!("CWD {remote}"))?.ok() {
            return Err(made.error());
        }
        for d in std::fs::read_dir(local).map_err(|e| local_error(local, e))?.flatten() {
            if self.stop.load(Ordering::Relaxed) {
                return Err(t!("job-disconnected").into());
            }
            let (from, to) = (d.path(), join(remote, &d.file_name().to_string_lossy()));
            let kind = d.file_type().map_err(|e| local_error(&from, e))?;
            let result = if kind.is_dir() {
                self.put_tree(&from, &to, depth + 1, failed)
            } else if from.is_file() {
                self.put_file(&from, &to, false, &mut |_| {})
            } else {
                // A link to a folder (followed, it could loop) or a socket.
                Ok(())
            };
            if let Err(error) = result {
                failed.push(error);
            }
        }
        Ok(())
    }

    fn remove_tree(&mut self, path: &str, depth: usize) -> Result<(), String> {
        if depth > DEEPEST {
            return Err(t!("ftp-too-deep").into());
        }
        for e in self.entries(path)? {
            let child = join(path, &e.name);
            if e.is_dir && !e.is_link {
                self.remove_tree(&child, depth + 1)?;
            } else {
                self.control.expect(&format!("DELE {child}"))?;
            }
        }
        // A server may refuse to remove the folder it's in, which LIST leaves us in.
        self.control.command(&format!("CWD {}", parent(path)))?;
        self.control.expect(&format!("RMD {path}")).map(drop)
    }

    fn chmod_tree(&mut self, path: &str, mode: u32, depth: usize) -> Result<(), String> {
        if depth > DEEPEST {
            return Err(t!("ftp-too-deep").into());
        }
        // Folders also get "open" (x) wherever they can be read, so they stay usable.
        let dir_mode = mode | ((mode & 0o444) >> 2);
        self.control.expect(&format!("SITE CHMOD {dir_mode:o} {path}"))?;
        for e in self.entries(path)? {
            let child = join(path, &e.name);
            if e.is_dir && !e.is_link {
                self.chmod_tree(&child, mode, depth + 1)?;
            } else if !e.is_link {
                self.control.expect(&format!("SITE CHMOD {mode:o} {child}"))?;
            }
        }
        Ok(())
    }
}

/// The first of what failed in a folder copy.
fn first(failed: Vec<String>) -> Result<(), String> {
    match failed.into_iter().next() {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

impl Server for Ftp {
    fn list(&mut self, path: &str) -> Result<Vec<Entry>, String> {
        self.ready()?;
        match self.entries(path) {
            // The server closed an idle connection: once more on a new one.
            Err(_) if self.control.broken => {
                self.ready()?;
                self.entries(path)
            }
            r => r,
        }
    }

    fn mkdir(&mut self, path: &str) -> Result<(), String> {
        self.ready()?;
        self.control.expect(&format!("MKD {path}")).map(drop)
    }

    fn rename(&mut self, from: &str, to: &str) -> Result<(), String> {
        self.ready()?;
        let r = self.control.command(&format!("RNFR {from}"))?;
        if r.code != 350 {
            return Err(r.error());
        }
        self.control.expect(&format!("RNTO {to}")).map(drop)
    }

    fn remove(&mut self, path: &str, dir: bool) -> Result<(), String> {
        self.ready()?;
        if dir { self.remove_tree(path, 0) } else { self.control.expect(&format!("DELE {path}")).map(drop) }
    }

    fn get(&mut self, remote: &str, local: &Path, dir: bool, resume: bool, started: &mut dyn FnMut(u64)) -> Result<(), String> {
        if !dir {
            return self.get_file(remote, local, resume, started);
        }
        let mut failed = Vec::new();
        self.get_tree(remote, local, 0, &mut failed)?;
        first(failed)
    }

    fn put(&mut self, local: &Path, remote: &str, dir: bool, resume: bool, started: &mut dyn FnMut(u64)) -> Result<(), String> {
        if !dir {
            return self.put_file(local, remote, resume, started);
        }
        let mut failed = Vec::new();
        self.put_tree(local, remote, 0, &mut failed)?;
        first(failed)
    }

    fn stat(&mut self, path: &str) -> Result<Option<Entry>, String> {
        self.ready()?;
        let name = path.rsplit('/').next().unwrap_or(path);
        if self.mlst {
            let r = self.control.command(&format!("MLST {path}"))?;
            if r.code == 550 {
                return Ok(None);
            }
            if (500..505).contains(&r.code) {
                self.mlst = false;
                return self.stat(path);
            }
            if !r.ok() {
                return Err(r.error());
            }
            // The facts are on the indented line, which names the whole path or just the file.
            let found = r.lines.iter().filter_map(|l| l.strip_prefix(' ')).find_map(|l| {
                let (facts, full) = l.split_once(' ')?;
                listing::parse_mlsd(&format!("{facts} {}", full.rsplit('/').next().unwrap_or(full)))
            });
            return found.map(Some).ok_or_else(|| t!("sftp-no-details").into());
        }
        Ok(self.entries(&parent(path))?.into_iter().find(|e| e.name == name))
    }

    fn chmod(&mut self, path: &str, mode: u32, recursive: bool) -> Result<(), String> {
        self.ready()?;
        if recursive { self.chmod_tree(path, mode, 0) } else { self.control.expect(&format!("SITE CHMOD {mode:o} {path}")).map(drop) }
    }

    fn dead(&mut self) -> bool {
        self.gone
    }

    fn idle(&mut self) {
        // A lost connection is made again when something is next asked.
        if !self.control.broken && self.control.command("NOOP").is_err() {
            self.control.broken = true;
        }
    }

    fn quit(mut self: Box<Self>) {
        if !self.control.broken {
            let _ = self.control.command("QUIT");
        }
    }
}

/// The path in `257 "/home/me" is the current folder`; a quote in it is doubled.
fn quoted(text: &str) -> Option<String> {
    let mut chars = text[text.find('"')? + 1..].chars().peekable();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        if c == '"' && chars.next_if_eq(&'"').is_none() {
            return Some(out);
        }
        out.push(c);
    }
    None
}

#[cfg(test)]
mod tests;
