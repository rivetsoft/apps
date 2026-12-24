//! A server session: one thread that logs in and then carries out requests in turn, whatever
//! the protocol. `sftp` and `ftp` are the two kinds of `Server` behind it.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use eframe::egui;
use rivet_connections::{Connection, Protocol};

use crate::listing::Entry;

/// A password and/or key passphrase for one login. Handed to ssh through its askpass hook
/// (this program, run with RIVET_FTP_ASKPASS set), never on a command line.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Secret {
    pub password: Option<String>,
    pub passphrase: Option<String>,
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Secret {{ password: {}, passphrase: {} }}", if self.password.is_some() { "…" } else { "none" }, if self.passphrase.is_some() { "…" } else { "none" })
    }
}

#[derive(Debug)]
pub enum Request {
    List(String),
    Mkdir(String),
    Rename(String, String),
    /// A file or a folder (with everything in it).
    Remove(String, bool),
    /// Server path → local path: (from, to, folder, carry on a part-sent file).
    Get(String, PathBuf, bool, bool),
    /// Local path → server path, the same way.
    Put(PathBuf, String, bool, bool),
    /// One file's size and date (answered with `Reply::Stat`).
    Stat(String),
    /// Permissions (octal); with `true`, for everything inside a folder too.
    Chmod(String, u32, bool),
}

#[derive(Debug)]
pub enum Reply {
    /// Logged in; the server's starting folder.
    Connected(String),
    Listing(String, Vec<Entry>),
    /// Request number, and an error if it failed.
    Done(u64, Option<String>),
    /// A `Stat` answer: the file, or None when it isn't there.
    Stat(u64, Option<Entry>),
    /// The server wants a password or passphrase (or refused the one given).
    AuthFailed(String),
    /// The server's certificate needs the person's trust: its fingerprint, and the one trusted
    /// before when it changed.
    Certificate(String, Option<String>),
    /// The request has begun writing where it's going, so a retry may carry on from there.
    Started(u64, u64),
    /// The session ended (could not log in, or the connection dropped).
    Closed(String),
}

/// What logging in can end in.
#[derive(Debug)]
pub enum OpenError {
    /// The server wants a password or passphrase (or refused the one given).
    Auth(String),
    /// The server's certificate isn't one the system or the person trusts: its fingerprint,
    /// and the one trusted before when it changed.
    Certificate(String, Option<String>),
    Failed(String),
}

/// What a protocol does on a logged-in server. Paths are absolute server paths.
pub trait Server {
    fn list(&mut self, path: &str) -> Result<Vec<Entry>, String>;
    fn mkdir(&mut self, path: &str) -> Result<(), String>;
    fn rename(&mut self, from: &str, to: &str) -> Result<(), String>;
    /// A file, or a folder with everything in it.
    fn remove(&mut self, path: &str, dir: bool) -> Result<(), String>;
    /// Download. `resume` carries on a part-written copy; `started` is called, with the bytes already there and not sent again,
    /// once the copy is
    /// being written, by protocols that can carry on.
    fn get(&mut self, remote: &str, local: &Path, dir: bool, resume: bool, started: &mut dyn FnMut(u64)) -> Result<(), String>;
    /// Upload, the same way.
    fn put(&mut self, local: &Path, remote: &str, dir: bool, resume: bool, started: &mut dyn FnMut(u64)) -> Result<(), String>;
    /// One file's details, or None when it isn't there.
    fn stat(&mut self, path: &str) -> Result<Option<Entry>, String>;
    fn chmod(&mut self, path: &str, mode: u32, recursive: bool) -> Result<(), String>;
    /// The session is over and nothing more can be asked of it.
    fn dead(&mut self) -> bool;
    /// Called now and then while nothing is asked, to keep the connection open.
    fn idle(&mut self) {}
    fn quit(self: Box<Self>);
}

/// How often an idle session is told it's idle.
const IDLE: Duration = Duration::from_secs(30);

/// Request numbers are never reused by a later session, whose answers would otherwise land on
/// what an earlier one asked for: finished rows stay in the transfer list.
static NEXT_REQUEST: AtomicU64 = AtomicU64::new(1);

pub struct Session {
    tx: Sender<(u64, Request)>,
    pub rx: Receiver<Reply>,
    /// Set when the window lets go of the session, to stop a transfer under way.
    stop: Arc<AtomicBool>,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Session {
    /// Log in on a background thread; `Connected` or `Closed` arrives on `rx`.
    pub fn open(conn: &Connection, ctx: egui::Context, secret: Option<Secret>, speed_limit_kbit: u32) -> Session {
        let (tx, req_rx) = channel::<(u64, Request)>();
        let (reply_tx, rx) = channel();
        let conn = conn.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        std::thread::spawn(move || {
            let send = |r: Reply| {
                let _ = reply_tx.send(r);
                ctx.request_repaint();
            };
            let opened = match conn.protocol {
                Protocol::Sftp => crate::sftp::open(&conn, secret.as_ref(), speed_limit_kbit, stopping),
                Protocol::Ftp | Protocol::Ftps => crate::ftp::open(&conn, secret.as_ref(), speed_limit_kbit, stopping),
            };
            match opened {
                Ok((server, home)) => {
                    send(Reply::Connected(home));
                    serve(server, req_rx, &send);
                }
                Err(OpenError::Auth(why)) => send(Reply::AuthFailed(why)),
                Err(OpenError::Certificate(seen, before)) => send(Reply::Certificate(seen, before)),
                Err(OpenError::Failed(why)) => send(Reply::Closed(why)),
            }
        });
        Session { tx, rx, stop }
    }

    /// Queue a request; returns its number (matched by `Reply::Done`).
    pub fn send(&mut self, r: Request) -> u64 {
        let id = NEXT_REQUEST.fetch_add(1, Ordering::Relaxed);
        let _ = self.tx.send((id, r));
        id
    }
}

/// Carry out requests until the window lets go of the session or the server does.
fn serve(mut server: Box<dyn Server>, requests: Receiver<(u64, Request)>, send: &dyn Fn(Reply)) {
    loop {
        let (id, req) = match requests.recv_timeout(IDLE) {
            Ok(r) => r,
            Err(RecvTimeoutError::Timeout) => {
                server.idle();
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => break,
        };
        let mut started = |there| send(Reply::Started(id, there));
        let result = match req {
            Request::List(path) => server.list(&path).map(|entries| send(Reply::Listing(path, entries))),
            Request::Mkdir(p) => server.mkdir(&p),
            Request::Rename(a, b) => server.rename(&a, &b),
            Request::Remove(p, dir) => server.remove(&p, dir),
            Request::Get(remote, local, dir, resume) => server.get(&remote, &local, dir, resume, &mut started),
            Request::Put(local, remote, dir, resume) => server.put(&local, &remote, dir, resume, &mut started),
            Request::Chmod(path, mode, recursive) => server.chmod(&path, mode, recursive),
            Request::Stat(path) => match server.stat(&path) {
                Ok(e) => {
                    send(Reply::Stat(id, e));
                    continue;
                }
                Err(e) => Err(e),
            },
        };
        match result {
            Err(e) if server.dead() => return send(Reply::Closed(e)),
            r => send(Reply::Done(id, r.err())),
        }
    }
    server.quit();
}

/// `/a/b` + `c` → `/a/b/c`
pub fn join(dir: &str, name: &str) -> String {
    if dir.ends_with('/') { format!("{dir}{name}") } else { format!("{dir}/{name}") }
}

/// The folder above (`/` stays `/`).
pub fn parent(path: &str) -> String {
    let t = path.trim_end_matches('/');
    match t.rfind('/') {
        Some(0) | None => "/".into(),
        Some(i) => t[..i].to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(join("/", "a"), "/a");
        assert_eq!(join("/a", "b"), "/a/b");
        assert_eq!(parent("/a/b/"), "/a");
        assert_eq!(parent("/a"), "/");
        assert_eq!(parent("/"), "/");
    }
}
