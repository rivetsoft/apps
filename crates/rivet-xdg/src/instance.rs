//! One copy of an app per desktop session: a later launch hands what it was asked to open to
//! the window already running, and exits.
//!
//! The first copy listens on a socket in the runtime folder, one per user and display. A later
//! launch connects, sends a `Message` (its arguments, its folder and the launcher's activation
//! token), gets "ok" back and exits; the running copy opens what it was sent. When nothing
//! answers, the later launch opens its own window as before, so a stuck socket never stops an
//! app from starting.
//!
//! ```ignore
//! let inbox = match instance::claim("rivet-mail", &instance::Message::from_args(std::env::args().skip(1))) {
//!     instance::Claim::Handed => return,
//!     instance::Claim::First(inbox) => Some(inbox),
//!     instance::Claim::Alone => None,
//! };
//! // Once the window is up:
//! let rx = inbox.map(|i| i.serve(move || ctx.request_repaint()));
//! // Each frame: while let Some(m) = rx.as_ref().and_then(|r| r.try_recv().ok()) { … }
//! ```
//!
//! On the wire a message is fields, each `kind\0value\0`, the format Rivet Terminal has used
//! since its first version, so Terminal's own fields (`dir`, `exec`, `arg`, `env`) still read.

use std::io::{Read, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

/// The most a message may hold; anything longer is cut off and dropped.
const MAX: u64 = 1 << 20;
const WAIT: Duration = Duration::from_secs(2);

/// What a launch hands to the running copy: fields of a kind and a value, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Message {
    pub fields: Vec<(String, String)>,
}

impl Message {
    pub fn new() -> Self {
        Self::default()
    }

    /// This launch: each argument as an `arg`, the folder it was started in as `dir`, and the
    /// launcher's activation token as `token`, so the running window can come to the front.
    pub fn from_args<S: Into<String>>(args: impl IntoIterator<Item = S>) -> Self {
        let mut m = Self::new();
        for a in args {
            m.push("arg", a);
        }
        if let Ok(d) = std::env::current_dir() {
            m.push("dir", d.to_string_lossy());
        }
        if let Some(t) = std::env::var("XDG_ACTIVATION_TOKEN").ok().or_else(|| std::env::var("DESKTOP_STARTUP_ID").ok()).filter(|t| !t.is_empty()) {
            m.push("token", t);
        }
        m
    }

    pub fn push(&mut self, kind: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.fields.push((kind.into(), value.into()));
        self
    }

    /// The first value of a kind.
    pub fn get(&self, kind: &str) -> Option<&str> {
        self.fields.iter().find(|(k, _)| k == kind).map(|(_, v)| v.as_str())
    }

    /// Every value of a kind, in order.
    pub fn all<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.fields.iter().filter(move |(k, _)| k == kind).map(|(_, v)| v.as_str())
    }

    /// The arguments, in order.
    pub fn args(&self) -> Vec<String> {
        self.all("arg").map(String::from).collect()
    }

    /// The folder the launch started in, for arguments that are relative paths.
    pub fn dir(&self) -> Option<PathBuf> {
        self.get("dir").map(PathBuf::from)
    }

    /// The launcher's activation token, if it gave one.
    pub fn token(&self) -> Option<&str> {
        self.get("token")
    }

    /// Fields, each `kind\0value\0`. A NUL inside a field (which no path or argument holds)
    /// would end it early.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for (k, v) in &self.fields {
            out.extend_from_slice(k.as_bytes());
            out.push(0);
            out.extend_from_slice(v.as_bytes());
            out.push(0);
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Self {
        let bytes = bytes.strip_suffix(&[0]).unwrap_or(bytes);
        let mut m = Self::new();
        if bytes.is_empty() {
            return m;
        }
        let parts: Vec<String> = bytes.split(|b| *b == 0).map(|f| String::from_utf8_lossy(f).into_owned()).collect();
        for [k, v] in parts.as_chunks::<2>().0 {
            m.push(k.clone(), v.clone());
        }
        m
    }
}

/// How a launch went.
pub enum Claim {
    /// A running copy took the message: this one should exit.
    Handed,
    /// This is the first copy: serve the inbox once the window is up.
    First(Inbox),
    /// No copy answered and the socket couldn't be made: open a window, alone.
    Alone,
}

/// The socket for `app` ("rivet-mail"): in the runtime folder, one per display, so a second
/// login on another display gets its own copy.
pub fn socket_path(app: &str) -> PathBuf {
    let display = std::env::var("WAYLAND_DISPLAY").or_else(|_| std::env::var("DISPLAY")).unwrap_or_default();
    runtime_dir().join(socket_name(app, &display))
}

fn socket_name(app: &str, display: &str) -> String {
    let display: String = display.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
    format!("{app}-{display}.sock")
}

/// `$XDG_RUNTIME_DIR`, or a folder of the user's own in the temporary folder.
fn runtime_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("XDG_RUNTIME_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    // SAFETY: getuid can't fail.
    std::env::temp_dir().join(format!("rivet-{}", unsafe { libc::getuid() }))
}

/// Hand `msg` to the running copy, or become the first.
pub fn claim(app: &str, msg: &Message) -> Claim {
    claim_at(&socket_path(app), msg)
}

fn claim_at(path: &Path, msg: &Message) -> Claim {
    if send_to(path, msg) {
        return Claim::Handed;
    }
    if let Some(inbox) = listen_at(path) {
        return Claim::First(inbox);
    }
    // Another launch started listening between the two: hand it over after all.
    if send_to(path, msg) { Claim::Handed } else { Claim::Alone }
}

/// Send `msg` to the running copy of `app`. True when it said it would open it.
pub fn send(app: &str, msg: &Message) -> bool {
    send_to(&socket_path(app), msg)
}

fn send_to(path: &Path, msg: &Message) -> bool {
    ask_at(path, msg).is_some()
}

/// Send `msg` to the running copy of `app` and wait for its reply (a tray asking a recorder how
/// it's doing). None when no copy is running or it didn't answer; an empty `Message` when it took
/// the message and had nothing to say.
pub fn ask(app: &str, msg: &Message) -> Option<Message> {
    ask_at(&socket_path(app), msg)
}

fn ask_at(path: &Path, msg: &Message) -> Option<Message> {
    let mut s = UnixStream::connect(path).ok()?;
    let _ = s.set_write_timeout(Some(WAIT));
    let _ = s.set_read_timeout(Some(WAIT));
    if !same_user(&s) || s.write_all(&msg.encode()).is_err() || s.shutdown(std::net::Shutdown::Write).is_err() {
        return None;
    }
    let mut answer = Vec::new();
    (&mut s).take(MAX + 1).read_to_end(&mut answer).ok()?;
    // "ok", a line break, then the reply.
    let (head, rest) = match answer.iter().position(|b| *b == b'\n') {
        Some(i) => (&answer[..i], &answer[i + 1..]),
        None => (&answer[..], &[][..]),
    };
    (String::from_utf8_lossy(head).trim() == "ok").then(|| Message::decode(rest))
}

/// Start listening as the first copy of `app` (None when the socket can't be made, or another
/// copy holds it).
pub fn listen(app: &str) -> Option<Inbox> {
    listen_at(&socket_path(app))
}

fn listen_at(path: &Path) -> Option<Inbox> {
    if let Some(d) = path.parent() {
        let _ = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(d);
    }
    // A socket left by a copy that ended: nothing answers it any more.
    if path.exists() && UnixStream::connect(path).is_err() {
        let _ = std::fs::remove_file(path);
    }
    UnixListener::bind(path).ok().map(|listener| Inbox { listener })
}

/// The first copy's socket, before it takes messages.
pub struct Inbox {
    listener: UnixListener,
}

impl Inbox {
    /// Take messages on a thread of their own, calling `wake` after each (to repaint the
    /// window, which then reads the receiver). Stops when the receiver is dropped.
    pub fn serve(self, wake: impl Fn() + Send + 'static) -> Receiver<Message> {
        let (tx, rx) = channel();
        self.serve_with(move |m| {
            let sent = tx.send(m).is_ok();
            if sent {
                wake();
            }
            sent
        });
        rx
    }

    /// Take messages on a thread of their own, handing each to `on`; the sender hears "ok"
    /// when `on` returns true. Stops when `on` returns false.
    pub fn serve_with(self, mut on: impl FnMut(Message) -> bool + Send + 'static) {
        self.serve_replies(move |m| on(m).then(Message::new));
    }

    /// Take messages on a thread of their own and answer each: `on` gives the reply, which the
    /// sender gets from `ask` (an empty `Message` for none). Stops when `on` gives None.
    pub fn serve_replies(self, mut on: impl FnMut(Message) -> Option<Message> + Send + 'static) {
        std::thread::spawn(move || {
            for conn in self.listener.incoming() {
                let Ok(mut s) = conn else { continue };
                if !same_user(&s) {
                    continue;
                }
                let _ = s.set_read_timeout(Some(WAIT));
                let _ = s.set_write_timeout(Some(WAIT));
                let mut bytes = Vec::new();
                if (&mut s).take(MAX + 1).read_to_end(&mut bytes).is_err() || bytes.len() as u64 > MAX {
                    continue;
                }
                let Some(reply) = on(Message::decode(&bytes)) else { break };
                let mut out = b"ok\n".to_vec();
                out.extend(reply.encode());
                let _ = s.write_all(&out);
            }
        });
    }
}

/// The other end runs as this user (the runtime folder is private, but the fallback folder in
/// the temporary folder may not be).
#[cfg(any(target_os = "linux", target_os = "android"))]
fn same_user(s: &UnixStream) -> bool {
    use std::os::fd::AsRawFd;
    let mut cred = libc::ucred { pid: 0, uid: 0, gid: 0 };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: getsockopt writes at most `len` bytes into `cred`.
    let r = unsafe { libc::getsockopt(s.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, (&raw mut cred).cast(), &mut len) };
    // SAFETY: getuid can't fail.
    r == 0 && cred.uid == unsafe { libc::getuid() }
}

/// The BSDs and macOS have no `SO_PEERCRED`; `getpeereid` asks the same question.
#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn same_user(s: &UnixStream) -> bool {
    use std::os::fd::AsRawFd;
    let (mut uid, mut gid) = (0, 0);
    // SAFETY: getpeereid writes one uid and one gid.
    let r = unsafe { libc::getpeereid(s.as_raw_fd(), &mut uid, &mut gid) };
    // SAFETY: getuid can't fail.
    r == 0 && uid == unsafe { libc::getuid() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_socket(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rivet-instance-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d.join("app.sock")
    }

    #[test]
    fn a_message_reads_back() {
        let mut m = Message::new();
        m.push("arg", "mailto:sam@example.org?subject=Hi there").push("arg", "").push("dir", "/tmp/a b").push("token", "abc").push("env", "PATH=/usr/bin");
        let back = Message::decode(&m.encode());
        assert_eq!(back, m);
        assert_eq!(back.args(), ["mailto:sam@example.org?subject=Hi there", ""]);
        assert_eq!(back.dir(), Some(PathBuf::from("/tmp/a b")));
        assert_eq!(back.token(), Some("abc"));
        assert_eq!(Message::decode(b""), Message::new());
        assert_eq!(Message::decode(&Message::new().encode()), Message::new());
    }

    #[test]
    fn terminals_old_requests_still_read() {
        let bytes = b"dir\0/home/sam\0exec\0htop\0arg\0-d\0arg\x005\0env\0A=b\0";
        let m = Message::decode(bytes);
        assert_eq!(m.get("exec"), Some("htop"));
        assert_eq!(m.args(), ["-d", "5"]);
        assert_eq!(m.encode(), bytes);
    }

    #[test]
    fn socket_names() {
        assert_eq!(socket_name("rivet-terminal", "wayland-1"), "rivet-terminal-wayland-1.sock");
        assert_eq!(socket_name("rivet-mail", ":0.0"), "rivet-mail-_0_0.sock");
    }

    #[test]
    fn the_second_launch_hands_over() {
        let path = temp_socket("hand");
        let Claim::First(inbox) = claim_at(&path, &Message::new()) else { panic!("the first launch should listen") };
        let rx = inbox.serve(|| {});
        let mut m = Message::new();
        m.push("arg", "~/Notes/Today.md");
        assert!(matches!(claim_at(&path, &m), Claim::Handed));
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), m);
        // A window that stopped taking messages: the next launch opens its own.
        drop(rx);
        assert!(!send_to(&path, &m));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_question_gets_its_answer() {
        let path = temp_socket("ask");
        let inbox = listen_at(&path).expect("listen");
        inbox.serve_replies(|m| {
            let mut r = Message::new();
            r.push("state", if m.get("ask") == Some("status") { "recording" } else { "?" });
            Some(r)
        });
        let mut q = Message::new();
        q.push("ask", "status");
        assert_eq!(ask_at(&path, &q).and_then(|r| r.get("state").map(str::to_string)).as_deref(), Some("recording"));
        assert!(send_to(&path, &q), "a plain send still counts as taken");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_left_socket_is_taken_over() {
        let path = temp_socket("stale");
        let first = listen_at(&path).expect("listen");
        drop(first);
        assert!(path.exists() && !send_to(&path, &Message::new()));
        assert!(matches!(claim_at(&path, &Message::new()), Claim::First(_)));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_running_copy_is_not_replaced() {
        let path = temp_socket("held");
        let _first = listen_at(&path).expect("listen");
        assert!(listen_at(&path).is_none());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn the_other_end_is_this_user() {
        let (a, _b) = UnixStream::pair().unwrap();
        assert!(same_user(&a));
    }
}
