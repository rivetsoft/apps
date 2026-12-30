//! Softcore against clients that misbehave: a hostile Wayland client that speaks the wire
//! format itself, so it can say what a well-behaved library never would (sizes of zero and
//! of two billion, buffers whose memory shrinks under the compositor, objects used after
//! they are gone, requests in the wrong order, thousands of them at once, and a socket nobody
//! reads). Whatever it does, Softcore has to keep running, keep answering other clients and
//! keep its memory.
//!
//! The named checks each hold a way Softcore once fell over, or a place it could; the fuzz
//! checks write requests at random from the protocols' own descriptions
//! (tests/hostile/protocols.txt, made by tests/hostile/gen.py), mostly well-formed so they
//! get deep, with a seed that is printed and can be given again.
//!
//! Not run by default (they start a compositor). Run them with:
//!
//!     cargo test -p softcore --test hostile -- --ignored --nocapture
//!
//! HOSTILE_SEED=N and HOSTILE_ROUNDS=N choose the fuzz checks' seed and length, and
//! HOSTILE_SESSION=N runs the one session a failure names;
//! SOFTCORE_SOFTWARE=1 draws in software, as a machine without a GPU does.
//!
//! Linux only: it looks at Softcore through /proc and lets a debugger in with prctl.

#![cfg(target_os = "linux")]
// The lists of misuses are slices of a name and a function, which is as plain as they get.
#![allow(clippy::type_complexity)]

use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, BufReader};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------------------
// The protocols, as data.

/// One misuse a check tries: what it is called in the output, and what the client does.
type Case<F> = (&'static str, F);

struct Arg {
    kind: u8,
    nullable: bool,
    iface: &'static str,
}

struct Msg {
    name: &'static str,
    since: u32,
    destructor: bool,
    args: Vec<Arg>,
}

#[derive(Default)]
struct Iface {
    version: u32,
    requests: Vec<Msg>,
    events: Vec<Msg>,
}

fn protocols() -> &'static HashMap<&'static str, Iface> {
    static TABLE: OnceLock<HashMap<&'static str, Iface>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table: HashMap<&'static str, Iface> = HashMap::new();
        for line in include_str!("hostile/protocols.txt").lines() {
            let f: Vec<&'static str> = line.split(' ').collect();
            let iface = table.entry(f[0]).or_default();
            iface.version = f[1].parse().unwrap();
            if f[2] == "-" {
                continue;
            }
            let mut args = Vec::new();
            let mut sig = f[7].trim_start_matches('-');
            while !sig.is_empty() {
                let nullable = sig.starts_with('?');
                sig = sig.trim_start_matches('?');
                let kind = sig.as_bytes()[0];
                sig = &sig[1..];
                let mut name = "";
                if kind == b'o' || kind == b'n' {
                    let end = sig.find(')').unwrap();
                    name = &sig[1..end];
                    sig = &sig[end + 1..];
                }
                args.push(Arg { kind, nullable, iface: name });
            }
            let msg = Msg { name: f[4], since: f[5].parse().unwrap(), destructor: f[6] == "d", args };
            if f[2] == "r" { iface.requests.push(msg) } else { iface.events.push(msg) }
        }
        table
    })
}

// ---------------------------------------------------------------------------------------
// A random number generator of our own, so a seed gives the same run again.

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() >> 11) as usize % n.max(1)
    }
    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }
}

// ---------------------------------------------------------------------------------------
// The client.

#[derive(Clone, Debug)]
enum V {
    I(i32),
    U(u32),
    /// A string's bytes, without the NUL.
    S(Vec<u8>),
    Null,
    A(Vec<u8>),
    /// A file to send (requests), or one that came (events; kept open by the client).
    H(RawFd),
    O(u32),
    /// A new object, named by the client: its id is what the request returns.
    New,
    /// wl_registry.bind's untyped new object.
    Bind(String, u32),
}

fn s(text: &str) -> V {
    V::S(text.as_bytes().to_vec())
}

#[derive(Debug)]
struct Ev {
    obj: u32,
    iface: &'static str,
    name: &'static str,
    args: Vec<V>,
}

impl Ev {
    fn is(&self, obj: u32, name: &str) -> bool {
        self.obj == obj && self.name == name
    }
    fn uint(&self, i: usize) -> u32 {
        match self.args[i] {
            V::U(v) => v,
            V::I(v) => v as u32,
            V::O(v) => v,
            _ => panic!("{}.{} argument {i} isn't a number", self.iface, self.name),
        }
    }
    fn text(&self, i: usize) -> String {
        match &self.args[i] {
            V::S(v) => String::from_utf8_lossy(v).into_owned(),
            _ => String::new(),
        }
    }
}

struct Obj {
    iface: &'static str,
    version: u32,
    /// Destroyed by this client; kept until the compositor says the id is free.
    dead: bool,
}

struct Client {
    sock: UnixStream,
    objects: BTreeMap<u32, Obj>,
    next: u32,
    globals: Vec<(u32, String, u32)>,
    inbuf: Vec<u8>,
    files: Vec<OwnedFd>,
    /// Why the connection ended: the compositor's protocol error, or its closing.
    dead: Option<String>,
    registry: u32,
}

impl Client {
    fn connect(sc: &Softcore) -> Client {
        // Connecting waits for as long as Softcore takes no new clients: on another thread, so
        // that shows as a client nobody answered and not as a check that never ends.
        let path = sc.runtime.join(&sc.display);
        let (tell, told) = std::sync::mpsc::channel();
        std::thread::spawn(move || tell.send(UnixStream::connect(path)));
        let (sock, dead) = match told.recv_timeout(Duration::from_secs(30)) {
            Ok(Ok(sock)) => (sock, None),
            Ok(Err(e)) => (UnixStream::pair().unwrap().0, Some(format!("couldn't reach softcore's socket: {e}"))),
            Err(_) => (UnixStream::pair().unwrap().0, Some("softcore took no new client in 30 seconds".to_string())),
        };
        sock.set_write_timeout(Some(Duration::from_secs(20))).unwrap();
        let mut c = Client { sock, objects: BTreeMap::new(), next: 2, globals: Vec::new(), inbuf: Vec::new(), files: Vec::new(), dead, registry: 0 };
        c.objects.insert(1, Obj { iface: "wl_display", version: 1, dead: false });
        c.registry = c.req(1, "get_registry", &[V::New]);
        let _ = c.roundtrip();
        c
    }

    fn alive(&self) -> bool {
        self.dead.is_none()
    }

    /// Bytes and files, as they are. Says false once the connection is gone.
    fn send(&mut self, bytes: &[u8], fds: &[RawFd]) -> bool {
        if self.dead.is_some() {
            return false;
        }
        let mut sent = 0;
        while sent < bytes.len() {
            let mut iov = libc::iovec { iov_base: bytes[sent..].as_ptr() as *mut _, iov_len: bytes.len() - sent };
            let mut control = [0u8; 256];
            let mut msg: libc::msghdr = unsafe { std::mem::zeroed() };
            msg.msg_iov = &mut iov;
            msg.msg_iovlen = 1;
            if sent == 0 && !fds.is_empty() {
                let len = std::mem::size_of_val(fds);
                msg.msg_control = control.as_mut_ptr().cast();
                msg.msg_controllen = unsafe { libc::CMSG_SPACE(len as u32) } as _;
                unsafe {
                    let c = libc::CMSG_FIRSTHDR(&msg);
                    (*c).cmsg_level = libc::SOL_SOCKET;
                    (*c).cmsg_type = libc::SCM_RIGHTS;
                    (*c).cmsg_len = libc::CMSG_LEN(len as u32) as _;
                    std::ptr::copy_nonoverlapping(fds.as_ptr().cast::<u8>(), libc::CMSG_DATA(c), len);
                }
            }
            let n = unsafe { libc::sendmsg(self.sock.as_raw_fd(), &msg, libc::MSG_NOSIGNAL) };
            if n < 0 {
                let e = std::io::Error::last_os_error();
                if e.kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                // What it said before it closed, if anything.
                self.pump(0);
                self.dead.get_or_insert(if e.kind() == std::io::ErrorKind::WouldBlock { "softcore stopped reading this client".into() } else { format!("closed ({e})") });
                return false;
            }
            sent += n as usize;
        }
        true
    }

    /// A message with a body made by hand, for what no description allows.
    fn raw(&mut self, obj: u32, opcode: u16, body: &[u8], fds: &[RawFd]) -> bool {
        let mut bytes = Vec::with_capacity(8 + body.len());
        bytes.extend(obj.to_ne_bytes());
        bytes.extend((((8 + body.len()) as u32) << 16 | opcode as u32).to_ne_bytes());
        bytes.extend(body);
        self.send(&bytes, fds)
    }

    fn fresh(&mut self, iface: &'static str, version: u32) -> u32 {
        let id = self.next;
        self.next += 1;
        self.objects.insert(id, Obj { iface, version, dead: false });
        id
    }

    /// A request by name. Returns the new object's id when it makes one, else 0. On a dead
    /// connection, or an object this client doesn't have, nothing is sent.
    fn req(&mut self, obj: u32, name: &str, args: &[V]) -> u32 {
        let Some(o) = self.objects.get(&obj) else { return 0 };
        let (iface, version) = (o.iface, o.version);
        let (opcode, msg) = protocols()[iface].requests.iter().enumerate().find(|(_, m)| m.name == name).unwrap_or_else(|| panic!("{iface} has no request {name}"));
        assert_eq!(msg.args.len(), args.len(), "{iface}.{name} takes {} arguments", msg.args.len());
        let mut body = Vec::new();
        let mut fds = Vec::new();
        let mut made = 0;
        for (arg, value) in msg.args.iter().zip(args) {
            match value {
                V::I(v) => body.extend(v.to_ne_bytes()),
                V::U(v) | V::O(v) => body.extend(v.to_ne_bytes()),
                V::Null => body.extend(0u32.to_ne_bytes()),
                V::S(v) => {
                    body.extend((v.len() as u32 + 1).to_ne_bytes());
                    body.extend(v);
                    body.push(0);
                    body.resize(body.len().next_multiple_of(4), 0);
                }
                V::A(v) => {
                    body.extend((v.len() as u32).to_ne_bytes());
                    body.extend(v);
                    body.resize(body.len().next_multiple_of(4), 0);
                }
                V::H(fd) => fds.push(*fd),
                V::New => {
                    made = self.fresh(if arg.iface.is_empty() { "wl_callback" } else { arg.iface }, version);
                    body.extend(made.to_ne_bytes());
                }
                V::Bind(interface, v) => {
                    let known = protocols().get_key_value(interface.as_str()).map_or("wl_callback", |(k, _)| *k);
                    made = self.fresh(known, *v);
                    body.extend((interface.len() as u32 + 1).to_ne_bytes());
                    body.extend(interface.as_bytes());
                    body.push(0);
                    body.resize(body.len().next_multiple_of(4), 0);
                    body.extend(v.to_ne_bytes());
                    body.extend(made.to_ne_bytes());
                }
            }
        }
        if msg.destructor
            && let Some(o) = self.objects.get_mut(&obj)
        {
            o.dead = true;
            // An object the compositor named is gone at once: it sends no delete_id for it.
            if obj >= 0xff00_0000 {
                self.objects.remove(&obj);
            }
        }
        self.raw(obj, opcode as u16, &body, &fds);
        made
    }

    /// Bind a global by its interface; 0 when Softcore doesn't offer it to this client.
    fn bind(&mut self, interface: &str) -> u32 {
        let Some((name, _, version)) = self.globals.iter().find(|g| g.1 == interface).cloned() else { return 0 };
        let version = version.min(protocols().get(interface).map_or(1, |i| i.version));
        self.req(self.registry, "bind", &[V::U(name), V::Bind(interface.into(), version)])
    }

    /// Read what has come, waiting up to a time for the first of it.
    fn pump(&mut self, wait_ms: i32) -> Vec<Ev> {
        let mut events = Vec::new();
        let mut wait = wait_ms;
        loop {
            let mut poll = libc::pollfd { fd: self.sock.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            if unsafe { libc::poll(&mut poll, 1, wait) } <= 0 {
                break;
            }
            wait = 0;
            let mut buf = [0u8; 65536];
            let mut control = [0u8; 1024];
            let mut iov = libc::iovec { iov_base: buf.as_mut_ptr().cast(), iov_len: buf.len() };
            let mut msg: libc::msghdr = unsafe { std::mem::zeroed() };
            msg.msg_iov = &mut iov;
            msg.msg_iovlen = 1;
            msg.msg_control = control.as_mut_ptr().cast();
            msg.msg_controllen = control.len() as _;
            let n = unsafe { libc::recvmsg(self.sock.as_raw_fd(), &mut msg, libc::MSG_DONTWAIT | libc::MSG_CMSG_CLOEXEC) };
            if n <= 0 {
                if n < 0 && matches!(std::io::Error::last_os_error().kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted) {
                    continue;
                }
                self.dead.get_or_insert("closed".into());
                break;
            }
            unsafe {
                let mut c = libc::CMSG_FIRSTHDR(&msg);
                while !c.is_null() {
                    if (*c).cmsg_level == libc::SOL_SOCKET && (*c).cmsg_type == libc::SCM_RIGHTS {
                        let count = ((*c).cmsg_len as usize - libc::CMSG_LEN(0) as usize) / 4;
                        for i in 0..count {
                            let fd = std::ptr::read_unaligned(libc::CMSG_DATA(c).add(i * 4).cast::<RawFd>());
                            self.files.push(OwnedFd::from_raw_fd(fd));
                        }
                    }
                    c = libc::CMSG_NXTHDR(&msg, c);
                }
            }
            self.inbuf.extend(&buf[..n as usize]);
            self.parse(&mut events);
        }
        events
    }

    fn parse(&mut self, events: &mut Vec<Ev>) {
        let word = |b: &[u8], at: usize| u32::from_ne_bytes(b[at..at + 4].try_into().unwrap());
        let mut next_file = self.files.len();
        while self.inbuf.len() >= 8 {
            let obj = word(&self.inbuf, 0);
            let (size, opcode) = ((word(&self.inbuf, 4) >> 16) as usize, (word(&self.inbuf, 4) & 0xffff) as usize);
            if size < 8 || self.inbuf.len() < size {
                break;
            }
            let body: Vec<u8> = self.inbuf.drain(..size).skip(8).collect();
            let Some((iface, version)) = self.objects.get(&obj).map(|o| (o.iface, o.version)) else { continue };
            let Some(msg) = protocols()[iface].events.get(opcode) else { continue };
            let mut args = Vec::new();
            let mut at = 0;
            for arg in &msg.args {
                if arg.kind != b'h' && at + 4 > body.len() {
                    break;
                }
                match arg.kind {
                    b'i' | b'f' => args.push(V::I(word(&body, at) as i32)),
                    b'u' => args.push(V::U(word(&body, at))),
                    b'o' => args.push(V::O(word(&body, at))),
                    b'n' => {
                        let id = word(&body, at);
                        if !arg.iface.is_empty() {
                            self.objects.insert(id, Obj { iface: arg.iface, version, dead: false });
                        }
                        args.push(V::O(id));
                    }
                    b's' | b'a' => {
                        let len = word(&body, at) as usize;
                        let bytes = body.get(at + 4..at + 4 + len).unwrap_or_default();
                        let bytes = if arg.kind == b's' { bytes.strip_suffix(&[0]).unwrap_or(bytes) } else { bytes };
                        args.push(if arg.kind == b's' { V::S(bytes.to_vec()) } else { V::A(bytes.to_vec()) });
                        at += len.next_multiple_of(4);
                    }
                    _ => {
                        next_file = next_file.saturating_sub(1);
                        args.push(V::H(self.files.get(next_file).map_or(-1, |f| f.as_raw_fd())));
                        continue;
                    }
                }
                at += 4;
            }
            let ev = Ev { obj, iface, name: msg.name, args };
            match (iface, msg.name) {
                ("wl_display", "error") => {
                    self.dead.get_or_insert(format!("protocol error on object {} (code {}): {}", ev.uint(0), ev.uint(1), ev.text(2)));
                }
                ("wl_display", "delete_id") => {
                    self.objects.remove(&ev.uint(0));
                }
                ("wl_registry", "global") => self.globals.push((ev.uint(0), ev.text(1), ev.uint(2))),
                _ if msg.destructor => {
                    self.objects.remove(&obj);
                }
                _ => {}
            }
            events.push(ev);
        }
    }

    /// Everything sent so far has been handled once this returns Ok, with what came back.
    /// Err says why the connection ended, or that Softcore didn't answer in time.
    fn roundtrip(&mut self) -> Result<Vec<Ev>, String> {
        self.roundtrip_within(60)
    }

    fn roundtrip_within(&mut self, seconds: u64) -> Result<Vec<Ev>, String> {
        let callback = self.req(1, "sync", &[V::New]);
        let deadline = Instant::now() + Duration::from_secs(seconds);
        let mut all = Vec::new();
        loop {
            let events = self.pump(200);
            let done = events.iter().any(|e| e.is(callback, "done"));
            all.extend(events);
            if done {
                return Ok(all);
            }
            if let Some(why) = &self.dead {
                return Err(why.clone());
            }
            if Instant::now() > deadline {
                return Err(format!("no answer in {seconds} seconds"));
            }
        }
    }

    /// A shared-memory buffer of a size, with its pool and the file behind it.
    fn buffer(&mut self, w: i32, h: i32) -> (u32, u32, OwnedFd) {
        let shm = self.bind("wl_shm");
        let len = (w * h * 4).max(4);
        let file = memfd(len as u64);
        let pool = self.req(shm, "create_pool", &[V::New, V::H(file.as_raw_fd()), V::I(len)]);
        let buffer = self.req(pool, "create_buffer", &[V::New, V::I(0), V::I(w), V::I(h), V::I(w * 4), V::U(1)]);
        (buffer, pool, file)
    }

    /// A window, shown: its wl_surface, xdg_surface and xdg_toplevel.
    fn window(&mut self, w: i32, h: i32) -> (u32, u32, u32) {
        let compositor = self.bind("wl_compositor");
        let wm = self.bind("xdg_wm_base");
        let surface = self.req(compositor, "create_surface", &[V::New]);
        let xdg = self.req(wm, "get_xdg_surface", &[V::New, V::O(surface)]);
        let top = self.req(xdg, "get_toplevel", &[V::New]);
        self.req(surface, "commit", &[]);
        let events = self.roundtrip().unwrap_or_default();
        if let Some(configure) = events.iter().rfind(|e| e.is(xdg, "configure")) {
            self.req(xdg, "ack_configure", &[V::U(configure.uint(0))]);
        }
        let (buffer, _, _) = self.buffer(w, h);
        self.req(surface, "attach", &[V::O(buffer), V::I(0), V::I(0)]);
        self.req(surface, "commit", &[]);
        let _ = self.roundtrip();
        (surface, xdg, top)
    }
}

fn memfd(len: u64) -> OwnedFd {
    let fd = unsafe { OwnedFd::from_raw_fd(libc::memfd_create(c"hostile".as_ptr(), libc::MFD_CLOEXEC)) };
    assert_eq!(unsafe { libc::ftruncate(fd.as_raw_fd(), len as i64) }, 0);
    fd
}

fn pipe() -> (OwnedFd, OwnedFd) {
    let mut fds = [0; 2];
    assert_eq!(unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) }, 0);
    unsafe { (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1])) }
}

// ---------------------------------------------------------------------------------------
// The compositor.

struct Softcore {
    child: Child,
    runtime: PathBuf,
    display: String,
    /// The longest a client that had only just arrived waited for its first answer.
    slowest: Duration,
}

impl Drop for Softcore {
    fn drop(&mut self) {
        println!("the longest wait for an answer: {} ms", self.slowest.as_millis());
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.runtime);
    }
}

impl Softcore {
    /// A headless Softcore in a runtime folder of its own, with settings of its own, so
    /// nothing of the desktop this runs under is touched.
    fn start(tag: &str) -> Softcore {
        let runtime = std::env::temp_dir().join(format!("softcore-hostile-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&runtime);
        std::fs::create_dir_all(&runtime).unwrap();
        std::fs::set_permissions(&runtime, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
        let settings = runtime.join("settings");
        // No key bindings: keys a virtual keyboard makes up must not start programs or end the session.
        std::fs::write(&settings, "xwayland = false\ndefault_binds = false\n").unwrap();
        let log = std::fs::File::create(runtime.join("log")).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_softcore"));
        // So a debugger this check starts can say where a Softcore that stopped answering is
        // (the kernel otherwise lets only a parent look).
        unsafe {
            std::os::unix::process::CommandExt::pre_exec(&mut command, || {
                libc::prctl(libc::PR_SET_PTRACER, libc::PR_SET_PTRACER_ANY);
                // As a login starts it: 1024 files, with more allowed for the asking.
                let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
                if libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) == 0 {
                    limit.rlim_cur = limit.rlim_max.min(1024);
                    libc::setrlimit(libc::RLIMIT_NOFILE, &limit);
                }
                Ok(())
            });
        }
        let mut child = command
            .args(["--headless", "--size", "640x480"])
            .env("XDG_RUNTIME_DIR", &runtime)
            .env("SOFTCORE_CONFIG", &settings)
            .env("RUST_BACKTRACE", "1")
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("DISPLAY")
            .env_remove("SOFTCORE_SOCKET")
            .stdout(Stdio::piped())
            .stderr(log)
            .stdin(Stdio::null())
            .spawn()
            .expect("couldn't start softcore");
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let mut display = String::new();
        while display.is_empty() {
            let line = lines.next().expect("softcore ended before saying where it is").unwrap();
            if let Some(v) = line.strip_prefix("WAYLAND_DISPLAY=") {
                display = v.to_string();
            }
        }
        // The rest of what it prints, so its pipe never fills.
        std::thread::spawn(move || for _ in lines {});
        Softcore { child, runtime, display, slowest: Duration::ZERO }
    }

    /// What Softcore said last, from its first panic if it had one; the whole of it is kept
    /// beside the runtime folder.
    fn log_tail(&self) -> String {
        let log = std::fs::read_to_string(self.runtime.join("log")).unwrap_or_default();
        let kept = self.runtime.with_extension("log");
        let _ = std::fs::write(&kept, &log);
        let lines: Vec<&str> = log.lines().collect();
        let from = lines.iter().position(|l| l.contains("panicked at")).unwrap_or(lines.len().saturating_sub(40));
        format!("{}\n(all of it: {})", lines[from..lines.len().min(from + 70)].join("\n"), kept.display())
    }

    /// Where every thread of a Softcore that stopped answering is, when gdb is installed.
    fn stacks(&self) -> String {
        let out = Command::new("gdb").args(["-p", &self.child.id().to_string(), "-batch", "-ex", "thread 1", "-ex", "bt 60", "-ex", "thread apply all bt 12"]).stderr(Stdio::null()).output();
        out.map(|o| String::from_utf8_lossy(&o.stdout).lines().filter(|l| l.starts_with('#') || l.starts_with("Thread")).collect::<Vec<_>>().join("\n")).unwrap_or_else(|_| "(gdb isn't installed: no stacks)".into())
    }

    /// Softcore's memory in use, in megabytes.
    fn memory(&self) -> u64 {
        let status = std::fs::read_to_string(format!("/proc/{}/status", self.child.id())).unwrap_or_default();
        status.lines().find_map(|l| l.strip_prefix("VmRSS:")).and_then(|v| v.split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0) / 1024
    }

    /// How many files Softcore has open.
    fn files(&self) -> usize {
        std::fs::read_dir(format!("/proc/{}/fd", self.child.id())).map(|d| d.count()).unwrap_or(0)
    }

    /// Still running, and still answering a client that has only just arrived.
    fn check(&mut self, after: &str) {
        if let Some(status) = self.child.try_wait().unwrap() {
            panic!("softcore ended ({status}) after {after}:\n{}", self.log_tail());
        }
        let asked = Instant::now();
        let mut probe = Client::connect(self);
        let answer = probe.roundtrip();
        self.slowest = self.slowest.max(asked.elapsed());
        if let Err(why) = answer {
            std::thread::sleep(Duration::from_millis(500));
            let ended = self.child.try_wait().unwrap();
            let stacks = if ended.is_none() { self.stacks() } else { String::new() };
            panic!("softcore {} after {after} ({why}), with {} files open:\n{}\n{stacks}", if ended.is_some() { "ended" } else { "stopped answering" }, self.files(), self.log_tail());
        }
        assert!(probe.globals.iter().any(|g| g.1 == "wl_compositor"), "softcore lost its globals after {after}");
    }
}

const IGNORE: &str = "starts a headless Softcore; run with --ignored";
const BIG: i32 = i32::MAX;

/// One buffer attached to a new window's surface and committed, however wrong the buffer is.
fn show(c: &mut Client, buffer: u32) -> u32 {
    let compositor = c.bind("wl_compositor");
    let wm = c.bind("xdg_wm_base");
    let surface = c.req(compositor, "create_surface", &[V::New]);
    let xdg = c.req(wm, "get_xdg_surface", &[V::New, V::O(surface)]);
    c.req(xdg, "get_toplevel", &[V::New]);
    c.req(surface, "commit", &[]);
    if let Some(configure) = c.roundtrip().unwrap_or_default().iter().rfind(|e| e.is(xdg, "configure")) {
        c.req(xdg, "ack_configure", &[V::U(configure.uint(0))]);
    }
    c.req(surface, "attach", &[V::O(buffer), V::I(0), V::I(0)]);
    c.req(surface, "damage_buffer", &[V::I(0), V::I(0), V::I(BIG), V::I(BIG)]);
    c.req(surface, "commit", &[]);
    let _ = c.roundtrip();
    surface
}

/// Wait while Softcore draws a few frames.
fn settle(sc: &mut Softcore) {
    std::thread::sleep(Duration::from_millis(300));
    sc.check("settling");
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn shm_buffers_of_impossible_sizes() {
    let _ = IGNORE;
    let mut sc = Softcore::start("shm");
    // Pools: no size, a negative one, far more than the file holds, a file that can't be mapped.
    for size in [0, -1, i32::MIN, BIG, 1 << 30] {
        let mut c = Client::connect(&sc);
        let shm = c.bind("wl_shm");
        let file = memfd(4096);
        let pool = c.req(shm, "create_pool", &[V::New, V::H(file.as_raw_fd()), V::I(size)]);
        let buffer = c.req(pool, "create_buffer", &[V::New, V::I(0), V::I(32), V::I(32), V::I(128), V::U(1)]);
        show(&mut c, buffer);
        sc.check(&format!("a pool of {size} bytes over a 4096-byte file"));
    }
    for what in ["pipe", "null", "socket"] {
        let mut c = Client::connect(&sc);
        let shm = c.bind("wl_shm");
        let (read, _write) = pipe();
        let null = std::fs::File::open("/dev/null").unwrap();
        let fd = match what {
            "pipe" => read.as_raw_fd(),
            "null" => null.as_raw_fd(),
            _ => c.sock.as_raw_fd(),
        };
        let pool = c.req(shm, "create_pool", &[V::New, V::H(fd), V::I(4096)]);
        let buffer = c.req(pool, "create_buffer", &[V::New, V::I(0), V::I(32), V::I(32), V::I(128), V::U(1)]);
        show(&mut c, buffer);
        sc.check(&format!("a pool made from a {what}"));
    }
    // A pool resized to nothing, to less than nothing, and to less than it was.
    for size in [0, -1, i32::MIN, 16] {
        let mut c = Client::connect(&sc);
        let shm = c.bind("wl_shm");
        let file = memfd(4096);
        let pool = c.req(shm, "create_pool", &[V::New, V::H(file.as_raw_fd()), V::I(4096)]);
        c.req(pool, "resize", &[V::I(size)]);
        assert!(c.roundtrip().is_err(), "a pool resized to {size} bytes wasn't refused");
        sc.check(&format!("a pool resized to {size} bytes"));
    }
    // Buffers: every way a size, a stride or an offset can be wrong, alone in its client so
    // each is tried whatever the others earn.
    let sizes = [0, 1, -1, 3, 32, 4096, 16384, 65536, BIG, i32::MIN, BIG / 4 + 1];
    for (i, &w) in sizes.iter().enumerate() {
        for &h in &sizes {
            for stride in [0, -4, w.wrapping_mul(4), w, BIG, w.wrapping_mul(4).wrapping_add(1)] {
                let mut c = Client::connect(&sc);
                let shm = c.bind("wl_shm");
                let file = memfd(1 << 20);
                let pool = c.req(shm, "create_pool", &[V::New, V::H(file.as_raw_fd()), V::I(1 << 20)]);
                for offset in [0, -1, 1, 1 << 20, BIG] {
                    c.req(pool, "create_buffer", &[V::New, V::I(offset), V::I(w), V::I(h), V::I(stride), V::U(1)]);
                }
                let buffer = c.req(pool, "create_buffer", &[V::New, V::I(0), V::I(w), V::I(h), V::I(stride), V::U([0, 1, 0x3231_564e, 0xdead_beef][i % 4])]);
                show(&mut c, buffer);
            }
        }
        sc.check(&format!("buffers {w} wide"));
    }
    settle(&mut sc);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn a_pool_that_shrinks_under_softcore() {
    let mut sc = Softcore::start("shrink");
    let mut c = Client::connect(&sc);
    let shm = c.bind("wl_shm");
    let len = 256 * 256 * 4;
    let file = memfd(len as u64);
    let pool = c.req(shm, "create_pool", &[V::New, V::H(file.as_raw_fd()), V::I(len)]);
    let buffer = c.req(pool, "create_buffer", &[V::New, V::I(0), V::I(256), V::I(256), V::I(1024), V::U(1)]);
    // The file loses its memory behind the pool's back: reading the buffer now faults.
    assert_eq!(unsafe { libc::ftruncate(file.as_raw_fd(), 0) }, 0);
    let surface = show(&mut c, buffer);
    sc.check("a window whose buffer's file was cut to nothing");
    // Shrinking through the protocol is an error; growing past the file isn't Softcore's to trust.
    c.req(pool, "resize", &[V::I(len * 4)]);
    let far = c.req(pool, "create_buffer", &[V::New, V::I(len * 3), V::I(256), V::I(256), V::I(1024), V::U(1)]);
    c.req(surface, "attach", &[V::O(far), V::I(0), V::I(0)]);
    c.req(surface, "damage_buffer", &[V::I(0), V::I(0), V::I(256), V::I(256)]);
    c.req(surface, "commit", &[]);
    let _ = c.roundtrip();
    sc.check("a buffer past the end of its file");
    // And again while it is on screen: full, shown, then cut, then damaged.
    let mut c = Client::connect(&sc);
    let (surface, _, _) = c.window(200, 200);
    let (buffer, _, file) = c.buffer(200, 200);
    for round in 0..20 {
        assert_eq!(unsafe { libc::ftruncate(file.as_raw_fd(), if round % 2 == 0 { 0 } else { 200 * 200 * 4 }) }, 0);
        c.req(surface, "attach", &[V::O(buffer), V::I(0), V::I(0)]);
        c.req(surface, "damage_buffer", &[V::I(0), V::I(0), V::I(200), V::I(200)]);
        c.req(surface, "commit", &[]);
        let _ = c.roundtrip();
    }
    // A screen copy into a buffer with nothing behind it.
    let manager = c.bind("zwlr_screencopy_manager_v1");
    let output = c.bind("wl_output");
    if manager != 0 {
        let frame = c.req(manager, "capture_output", &[V::New, V::I(1), V::O(output)]);
        let events = c.roundtrip().unwrap_or_default();
        if let Some(offer) = events.iter().find(|e| e.is(frame, "buffer")) {
            let (w, h, stride) = (offer.uint(1) as i32, offer.uint(2) as i32, offer.uint(3) as i32);
            let file = memfd((stride * h) as u64);
            let shm = shm_of(&mut c);
            let pool = c.req(shm, "create_pool", &[V::New, V::H(file.as_raw_fd()), V::I(stride * h)]);
            let target = c.req(pool, "create_buffer", &[V::New, V::I(0), V::I(w), V::I(h), V::I(stride), V::U(1)]);
            assert_eq!(unsafe { libc::ftruncate(file.as_raw_fd(), 0) }, 0);
            c.req(frame, "copy", &[V::O(target)]);
            let _ = c.roundtrip();
            std::thread::sleep(Duration::from_millis(300));
        }
    }
    sc.check("a screen copy into a buffer whose file was cut to nothing");
    settle(&mut sc);
}

fn shm_of(c: &mut Client) -> u32 {
    c.objects.iter().find(|(_, o)| o.iface == "wl_shm" && !o.dead).map(|(id, _)| *id).unwrap_or_else(|| c.bind("wl_shm"))
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn windows_made_and_destroyed_faster_than_they_are_drawn() {
    let mut sc = Softcore::start("churn");
    let before = sc.memory();
    let mut c = Client::connect(&sc);
    let compositor = c.bind("wl_compositor");
    let wm = c.bind("xdg_wm_base");
    let (buffer, _, _file) = c.buffer(64, 64);
    for round in 0..3000 {
        let surface = c.req(compositor, "create_surface", &[V::New]);
        let xdg = c.req(wm, "get_xdg_surface", &[V::New, V::O(surface)]);
        let top = c.req(xdg, "get_toplevel", &[V::New]);
        c.req(surface, "commit", &[]);
        match round % 5 {
            // Gone before its first configure.
            0 => {}
            // Shown without waiting to be told its size, then gone.
            1 => {
                c.req(surface, "attach", &[V::O(buffer), V::I(0), V::I(0)]);
                c.req(surface, "commit", &[]);
            }
            // The surface first, under its roles.
            2 => {
                c.req(surface, "destroy", &[]);
            }
            // Shown properly, hidden, shown again.
            3 => {
                if let Some(e) = c.roundtrip().unwrap_or_default().iter().rfind(|e| e.is(xdg, "configure")) {
                    c.req(xdg, "ack_configure", &[V::U(e.uint(0))]);
                }
                for b in [buffer, 0, buffer] {
                    c.req(surface, "attach", &[V::O(b), V::I(0), V::I(0)]);
                    c.req(surface, "commit", &[]);
                }
            }
            _ => {
                c.req(top, "set_fullscreen", &[V::Null]);
                c.req(top, "set_maximized", &[]);
                c.req(top, "set_minimized", &[]);
            }
        }
        c.req(top, "destroy", &[]);
        c.req(xdg, "destroy", &[]);
        c.req(surface, "destroy", &[]);
        if !c.alive() {
            c = Client::connect(&sc);
            c.bind("wl_compositor");
            c.bind("xdg_wm_base");
            c.buffer(64, 64);
        }
        if round % 500 == 0 {
            let _ = c.roundtrip();
            sc.check("making and destroying windows");
        }
    }
    let _ = c.roundtrip();
    // Clients that leave with their windows open, all at once.
    let mut crowd: Vec<Client> = (0..40).map(|_| Client::connect(&sc)).collect();
    for c in &mut crowd {
        c.window(100, 100);
    }
    drop(crowd);
    settle(&mut sc);
    let after = sc.memory();
    println!("memory: {before} MB before, {after} MB after");
    assert!(after < before + 200, "3000 windows that came and went left {} MB behind", after - before);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn xdg_shell_misused() {
    let mut sc = Softcore::start("xdg");
    // Each misuse in a client of its own, since most are protocol errors.
    let cases: &[Case<fn(&mut Client)>] = &[
        ("a minimum size above the maximum", |c| {
            let (surface, _, top) = c.window(100, 100);
            c.req(top, "set_min_size", &[V::I(5000), V::I(5000)]);
            c.req(top, "set_max_size", &[V::I(10), V::I(10)]);
            c.req(surface, "commit", &[]);
        }),
        ("sizes of two billion", |c| {
            let (surface, xdg, top) = c.window(100, 100);
            c.req(top, "set_min_size", &[V::I(BIG), V::I(BIG)]);
            c.req(top, "set_max_size", &[V::I(BIG), V::I(BIG)]);
            c.req(xdg, "set_window_geometry", &[V::I(BIG), V::I(BIG), V::I(BIG), V::I(BIG)]);
            c.req(surface, "commit", &[]);
            let _ = c.roundtrip();
            c.req(top, "set_fullscreen", &[V::Null]);
            c.req(top, "set_maximized", &[]);
            c.req(surface, "commit", &[]);
        }),
        ("sizes below zero", |c| {
            let (surface, xdg, top) = c.window(100, 100);
            for v in [-1, i32::MIN] {
                c.req(top, "set_max_size", &[V::I(v), V::I(v)]);
                c.req(top, "set_min_size", &[V::I(v), V::I(v)]);
                c.req(xdg, "set_window_geometry", &[V::I(v), V::I(v), V::I(v), V::I(v)]);
                c.req(surface, "commit", &[]);
            }
        }),
        ("a window geometry far outside its surface", |c| {
            let (surface, xdg, _) = c.window(100, 100);
            for (x, y, w, h) in [(BIG - 1, BIG - 1, BIG, BIG), (i32::MIN, i32::MIN, BIG, BIG), (0, 0, BIG, BIG), (-BIG, 0, 1, BIG)] {
                c.req(xdg, "set_window_geometry", &[V::I(x), V::I(y), V::I(w), V::I(h)]);
                c.req(surface, "commit", &[]);
                let _ = c.roundtrip();
            }
        }),
        ("a configure storm", |c| {
            let (surface, xdg, top) = c.window(100, 100);
            for i in 0..5000 {
                c.req(top, if i % 2 == 0 { "set_maximized" } else { "unset_maximized" }, &[]);
                c.req(top, if i % 3 == 0 { "set_fullscreen" } else { "unset_fullscreen" }, &if i % 3 == 0 { vec![V::Null] } else { vec![] });
                c.req(top, "set_min_size", &[V::I(i % 700), V::I(i % 500)]);
                c.req(surface, "commit", &[]);
                // Some are acked, late and out of order; most never are.
                if i % 50 == 0 {
                    let serials: Vec<u32> = c.pump(0).iter().filter(|e| e.is(xdg, "configure")).map(|e| e.uint(0)).collect();
                    if let Some(serial) = serials.first() {
                        c.req(xdg, "ack_configure", &[V::U(*serial)]);
                    }
                }
            }
        }),
        ("acks for configures never sent", |c| {
            let (surface, xdg, _) = c.window(100, 100);
            for serial in [0, 1, u32::MAX, 0x7fff_ffff] {
                c.req(xdg, "ack_configure", &[V::U(serial)]);
                c.req(surface, "commit", &[]);
            }
        }),
        ("two roles for one surface", |c| {
            let (surface, xdg, _) = c.window(100, 100);
            c.req(xdg, "get_toplevel", &[V::New]);
            let wm = c.bind("xdg_wm_base");
            c.req(wm, "get_xdg_surface", &[V::New, V::O(surface)]);
        }),
        ("a window that is its own parent, and parents in a ring", |c| {
            let (_, _, a) = c.window(100, 100);
            let (_, _, b) = c.window(100, 100);
            let (_, _, d) = c.window(100, 100);
            c.req(a, "set_parent", &[V::O(a)]);
            c.req(a, "set_parent", &[V::O(b)]);
            c.req(b, "set_parent", &[V::O(d)]);
            c.req(d, "set_parent", &[V::O(a)]);
            let _ = c.roundtrip();
            c.req(a, "set_fullscreen", &[V::Null]);
            c.req(b, "destroy", &[]);
        }),
        ("a menu whose parent is gone", |c| {
            let (_, xdg, top) = c.window(100, 100);
            let wm = c.bind("xdg_wm_base");
            let compositor = c.bind("wl_compositor");
            let seat = c.bind("wl_seat");
            let positioner = c.req(wm, "create_positioner", &[V::New]);
            c.req(positioner, "set_size", &[V::I(50), V::I(50)]);
            c.req(positioner, "set_anchor_rect", &[V::I(0), V::I(0), V::I(10), V::I(10)]);
            let surface = c.req(compositor, "create_surface", &[V::New]);
            let popup_xdg = c.req(wm, "get_xdg_surface", &[V::New, V::O(surface)]);
            let popup = c.req(popup_xdg, "get_popup", &[V::New, V::O(xdg), V::O(positioner)]);
            c.req(surface, "commit", &[]);
            let _ = c.roundtrip();
            // The parent goes first, which the protocol forbids; then the menu asks for the grab.
            c.req(top, "destroy", &[]);
            c.req(xdg, "destroy", &[]);
            c.req(popup, "grab", &[V::O(seat), V::U(0)]);
            c.req(popup, "reposition", &[V::O(positioner), V::U(7)]);
            c.req(surface, "commit", &[]);
        }),
        ("a menu that is its own parent, and menus in a ring", |c| {
            let (_, top_xdg, _) = c.window(100, 100);
            let wm = c.bind("xdg_wm_base");
            let compositor = c.bind("wl_compositor");
            let positioner = c.req(wm, "create_positioner", &[V::New]);
            c.req(positioner, "set_size", &[V::I(50), V::I(50)]);
            c.req(positioner, "set_anchor_rect", &[V::I(0), V::I(0), V::I(10), V::I(10)]);
            // A ring first: a menu, a menu on it, then the first made again as a child of the second.
            let first = c.req(compositor, "create_surface", &[V::New]);
            let first_xdg = c.req(wm, "get_xdg_surface", &[V::New, V::O(first)]);
            let first_popup = c.req(first_xdg, "get_popup", &[V::New, V::O(top_xdg), V::O(positioner)]);
            let second = c.req(compositor, "create_surface", &[V::New]);
            let second_xdg = c.req(wm, "get_xdg_surface", &[V::New, V::O(second)]);
            c.req(second_xdg, "get_popup", &[V::New, V::O(first_xdg), V::O(positioner)]);
            c.req(first_popup, "destroy", &[]);
            c.req(first_xdg, "get_popup", &[V::New, V::O(second_xdg), V::O(positioner)]);
            c.req(first, "commit", &[]);
            c.req(second, "commit", &[]);
            // And one that names itself, in case the ring was let through.
            let own = c.req(compositor, "create_surface", &[V::New]);
            let own_xdg = c.req(wm, "get_xdg_surface", &[V::New, V::O(own)]);
            c.req(own_xdg, "get_popup", &[V::New, V::O(own_xdg), V::O(positioner)]);
            c.req(own, "commit", &[]);
        }),
        ("windows made each other's parents through xdg-foreign", |c| {
            let (a_surface, _, a) = c.window(100, 100);
            let (b_surface, _, b) = c.window(100, 100);
            let exporter = c.bind("zxdg_exporter_v2");
            let importer = c.bind("zxdg_importer_v2");
            let a_out = c.req(exporter, "export_toplevel", &[V::New, V::O(a_surface)]);
            let b_out = c.req(exporter, "export_toplevel", &[V::New, V::O(b_surface)]);
            let events = c.roundtrip().unwrap_or_default();
            let handle = |of: u32| events.iter().find(|e| e.is(of, "handle")).map(|e| e.text(0)).unwrap_or_default();
            let a_in = c.req(importer, "import_toplevel", &[V::New, s(&handle(a_out))]);
            let b_in = c.req(importer, "import_toplevel", &[V::New, s(&handle(b_out))]);
            // Itself, then a ring of two, then a ring closed the ordinary way.
            c.req(a_in, "set_parent_of", &[V::O(a_surface)]);
            c.req(a_in, "set_parent_of", &[V::O(b_surface)]);
            c.req(b_in, "set_parent_of", &[V::O(a_surface)]);
            let _ = c.roundtrip();
            c.req(a, "set_parent", &[V::O(b)]);
            c.req(a, "set_fullscreen", &[V::Null]);
            c.req(b, "set_minimized", &[]);
            c.req(a_surface, "commit", &[]);
            c.req(b_surface, "commit", &[]);
            let _ = c.roundtrip();
            std::thread::sleep(Duration::from_millis(200));
            // Handles that were never given out.
            c.req(importer, "import_toplevel", &[V::New, s("")]);
            c.req(importer, "import_toplevel", &[V::New, V::S(vec![b'z'; 3000])]);
            c.req(a_out, "destroy", &[]);
            c.req(a_in, "set_parent_of", &[V::O(b_surface)]);
        }),
        ("a menu with no parent, grabbed", |c| {
            let wm = c.bind("xdg_wm_base");
            let compositor = c.bind("wl_compositor");
            let seat = c.bind("wl_seat");
            let positioner = c.req(wm, "create_positioner", &[V::New]);
            c.req(positioner, "set_size", &[V::I(50), V::I(50)]);
            c.req(positioner, "set_anchor_rect", &[V::I(0), V::I(0), V::I(10), V::I(10)]);
            let surface = c.req(compositor, "create_surface", &[V::New]);
            let xdg = c.req(wm, "get_xdg_surface", &[V::New, V::O(surface)]);
            let popup = c.req(xdg, "get_popup", &[V::New, V::Null, V::O(positioner)]);
            c.req(popup, "grab", &[V::O(seat), V::U(1)]);
            c.req(surface, "commit", &[]);
            let _ = c.roundtrip();
            let (buffer, _, _) = c.buffer(50, 50);
            c.req(surface, "attach", &[V::O(buffer), V::I(0), V::I(0)]);
            c.req(surface, "commit", &[]);
        }),
        ("menus inside menus, two hundred deep, grabbed with any serial", |c| {
            let (_, mut parent, _) = c.window(100, 100);
            let wm = c.bind("xdg_wm_base");
            let compositor = c.bind("wl_compositor");
            let seat = c.bind("wl_seat");
            let (buffer, _, _) = c.buffer(20, 20);
            let mut made = Vec::new();
            for depth in 0..200 {
                let positioner = c.req(wm, "create_positioner", &[V::New]);
                c.req(positioner, "set_size", &[V::I(20), V::I(20)]);
                c.req(positioner, "set_anchor_rect", &[V::I(depth), V::I(depth), V::I(BIG), V::I(BIG)]);
                c.req(positioner, "set_offset", &[V::I(BIG), V::I(i32::MIN)]);
                c.req(positioner, "set_constraint_adjustment", &[V::U(63)]);
                let surface = c.req(compositor, "create_surface", &[V::New]);
                let xdg = c.req(wm, "get_xdg_surface", &[V::New, V::O(surface)]);
                let popup = c.req(xdg, "get_popup", &[V::New, V::O(parent), V::O(positioner)]);
                c.req(popup, "grab", &[V::O(seat), V::U(depth as u32)]);
                c.req(surface, "commit", &[]);
                made.push((popup, xdg, surface));
                parent = xdg;
            }
            // Each is shown once it has been told where it goes.
            let events = c.roundtrip().unwrap_or_default();
            for (_, xdg, surface) in &made {
                if let Some(e) = events.iter().rfind(|e| e.is(*xdg, "configure")) {
                    c.req(*xdg, "ack_configure", &[V::U(e.uint(0))]);
                    c.req(*surface, "attach", &[V::O(buffer), V::I(0), V::I(0)]);
                    c.req(*surface, "commit", &[]);
                }
            }
            let _ = c.roundtrip();
            std::thread::sleep(Duration::from_millis(200));
            // From the bottom up, the wrong way round.
            for (popup, xdg, surface) in made {
                c.req(popup, "destroy", &[]);
                c.req(xdg, "destroy", &[]);
                c.req(surface, "destroy", &[]);
            }
        }),
        ("a menu of no size, anchored nowhere", |c| {
            let (_, parent, _) = c.window(100, 100);
            let wm = c.bind("xdg_wm_base");
            let compositor = c.bind("wl_compositor");
            for (w, h) in [(1, 1), (BIG, BIG), (BIG, 1), (0, 0), (-5, -5)] {
                let positioner = c.req(wm, "create_positioner", &[V::New]);
                c.req(positioner, "set_size", &[V::I(w), V::I(h)]);
                c.req(positioner, "set_anchor_rect", &[V::I(BIG), V::I(BIG), V::I(w), V::I(h)]);
                c.req(positioner, "set_parent_size", &[V::I(w), V::I(h)]);
                let surface = c.req(compositor, "create_surface", &[V::New]);
                let xdg = c.req(wm, "get_xdg_surface", &[V::New, V::O(surface)]);
                c.req(xdg, "get_popup", &[V::New, V::O(parent), V::O(positioner)]);
                c.req(surface, "commit", &[]);
                let _ = c.roundtrip();
            }
        }),
        ("moves, resizes and menus asked for with made-up serials", |c| {
            let (_, _, top) = c.window(100, 100);
            let seat = c.bind("wl_seat");
            for serial in [0, 1, 99, u32::MAX] {
                c.req(top, "move", &[V::O(seat), V::U(serial)]);
                c.req(top, "resize", &[V::O(seat), V::U(serial), V::U(15)]);
                c.req(top, "show_window_menu", &[V::O(seat), V::U(serial), V::I(BIG), V::I(i32::MIN)]);
            }
        }),
        ("titles as long as a message holds, and not text", |c| {
            let (_, _, top) = c.window(100, 100);
            c.req(top, "set_title", &[V::S(vec![b'x'; 3900])]);
            c.req(top, "set_app_id", &[V::S(vec![0xff, 0xfe, 0x80, 0xc0])]);
            c.req(top, "set_title", &[V::S(vec![0xf0, 0x9f])]);
            c.req(top, "set_title", &[V::S(Vec::new())]);
        }),
        ("an icon changed after it was given to a window", |c| {
            let (_, _, top) = c.window(100, 100);
            let icons = c.bind("xdg_toplevel_icon_manager_v1");
            let icon = c.req(icons, "create_icon", &[V::New]);
            let (buffer, _, _) = c.buffer(32, 32);
            c.req(icon, "add_buffer", &[V::O(buffer), V::I(1)]);
            c.req(icons, "set_icon", &[V::O(top), V::O(icon)]);
            c.req(icon, "set_name", &[s("hostile")]);
            c.req(icon, "add_buffer", &[V::O(buffer), V::I(BIG)]);
        }),
        ("a window as a pointer, an icon and a child of itself", |c| {
            let (surface, _, _) = c.window(100, 100);
            let seat = c.bind("wl_seat");
            let pointer = c.req(seat, "get_pointer", &[V::New]);
            c.req(pointer, "set_cursor", &[V::U(0), V::O(surface), V::I(BIG), V::I(i32::MIN)]);
            let sub = c.bind("wl_subcompositor");
            c.req(sub, "get_subsurface", &[V::New, V::O(surface), V::O(surface)]);
        }),
    ];
    for (what, case) in cases {
        let mut c = Client::connect(&sc);
        case(&mut c);
        let end = c.roundtrip();
        println!("{what}: {}", end.err().unwrap_or_else(|| "taken".into()));
        std::thread::sleep(Duration::from_millis(100));
        sc.check(what);
        drop(c);
        sc.check(&format!("{what}, and its client leaving"));
    }
    settle(&mut sc);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn layer_shell_misused() {
    let mut sc = Softcore::start("layer");
    let cases: &[Case<fn(&mut Client, u32, u32, u32)>] = &[
        ("a panel of no size with nothing to stretch between", |c, shell, surface, _| {
            let layer = c.req(shell, "get_layer_surface", &[V::New, V::O(surface), V::Null, V::U(2), s("hostile")]);
            c.req(layer, "set_size", &[V::U(0), V::U(0)]);
            c.req(surface, "commit", &[]);
        }),
        ("a panel four billion pixels across, with margins and a zone to match", |c, shell, surface, _| {
            let layer = c.req(shell, "get_layer_surface", &[V::New, V::O(surface), V::Null, V::U(3), s("hostile")]);
            for (size, zone, margin) in [(u32::MAX, BIG, BIG), (0x7fff_ffff, i32::MIN, i32::MIN), (1, -1, -BIG), (0x8000_0000, BIG, -1)] {
                c.req(layer, "set_size", &[V::U(size), V::U(size)]);
                c.req(layer, "set_anchor", &[V::U(15)]);
                c.req(layer, "set_exclusive_zone", &[V::I(zone)]);
                c.req(layer, "set_margin", &[V::I(margin), V::I(margin), V::I(margin), V::I(margin)]);
                c.req(surface, "commit", &[]);
                let events = c.roundtrip().unwrap_or_default();
                if let Some(e) = events.iter().rfind(|e| e.is(layer, "configure")) {
                    c.req(layer, "ack_configure", &[V::U(e.uint(0))]);
                    let (buffer, _, _) = c.buffer(64, 64);
                    c.req(surface, "attach", &[V::O(buffer), V::I(0), V::I(0)]);
                    c.req(surface, "commit", &[]);
                    let _ = c.roundtrip();
                }
            }
        }),
        ("panels on every edge that leave no room at all", |c, shell, _, compositor| {
            for anchor in [1 | 4 | 8, 2 | 4 | 8, 1 | 2 | 4, 1 | 2 | 8] {
                let surface = c.req(compositor, "create_surface", &[V::New]);
                let layer = c.req(shell, "get_layer_surface", &[V::New, V::O(surface), V::Null, V::U(2), s("hostile")]);
                c.req(layer, "set_anchor", &[V::U(anchor)]);
                c.req(layer, "set_size", &[V::U(if anchor & 12 == 12 { 0 } else { 5000 }), V::U(if anchor & 3 == 3 { 0 } else { 5000 })]);
                c.req(layer, "set_exclusive_zone", &[V::I(5000)]);
                c.req(layer, "set_keyboard_interactivity", &[V::U(1)]);
                c.req(surface, "commit", &[]);
                let events = c.roundtrip().unwrap_or_default();
                if let Some(e) = events.iter().rfind(|e| e.is(layer, "configure")) {
                    c.req(layer, "ack_configure", &[V::U(e.uint(0))]);
                    let (buffer, _, _) = c.buffer(e.uint(1).clamp(1, 640) as i32, e.uint(2).clamp(1, 480) as i32);
                    c.req(surface, "attach", &[V::O(buffer), V::I(0), V::I(0)]);
                    c.req(surface, "commit", &[]);
                }
            }
            // A window opened into what is left.
            c.window(100, 100);
        }),
        ("a layer, an edge and a keyboard mode that don't exist", |c, shell, surface, _| {
            let layer = c.req(shell, "get_layer_surface", &[V::New, V::O(surface), V::Null, V::U(77), s("")]);
            c.req(layer, "set_layer", &[V::U(u32::MAX)]);
            c.req(layer, "set_keyboard_interactivity", &[V::U(9)]);
            c.req(layer, "set_exclusive_edge", &[V::U(3)]);
            c.req(layer, "set_anchor", &[V::U(u32::MAX)]);
            c.req(surface, "commit", &[]);
        }),
        ("a panel shown before it is told its size, then acked with made-up serials", |c, shell, surface, _| {
            let layer = c.req(shell, "get_layer_surface", &[V::New, V::O(surface), V::Null, V::U(2), s("hostile")]);
            c.req(layer, "set_size", &[V::U(10), V::U(10)]);
            let (buffer, _, _) = c.buffer(10, 10);
            c.req(layer, "ack_configure", &[V::U(12345)]);
            c.req(surface, "attach", &[V::O(buffer), V::I(0), V::I(0)]);
            c.req(surface, "commit", &[]);
        }),
        ("a panel whose surface goes first, with a menu on it", |c, shell, surface, compositor| {
            let layer = c.req(shell, "get_layer_surface", &[V::New, V::O(surface), V::Null, V::U(2), s("hostile")]);
            c.req(layer, "set_size", &[V::U(10), V::U(10)]);
            c.req(surface, "commit", &[]);
            let wm = c.bind("xdg_wm_base");
            let seat = c.bind("wl_seat");
            let positioner = c.req(wm, "create_positioner", &[V::New]);
            c.req(positioner, "set_size", &[V::I(50), V::I(50)]);
            c.req(positioner, "set_anchor_rect", &[V::I(0), V::I(0), V::I(10), V::I(10)]);
            let menu = c.req(compositor, "create_surface", &[V::New]);
            let xdg = c.req(wm, "get_xdg_surface", &[V::New, V::O(menu)]);
            let popup = c.req(xdg, "get_popup", &[V::New, V::Null, V::O(positioner)]);
            c.req(layer, "get_popup", &[V::O(popup)]);
            c.req(popup, "grab", &[V::O(seat), V::U(0)]);
            c.req(menu, "commit", &[]);
            let _ = c.roundtrip();
            c.req(surface, "destroy", &[]);
            c.req(layer, "get_popup", &[V::O(popup)]);
            c.req(menu, "commit", &[]);
        }),
        ("a thousand panels that take every key, left open", |c, shell, _, compositor| {
            for i in 0..1000 {
                let surface = c.req(compositor, "create_surface", &[V::New]);
                let layer = c.req(shell, "get_layer_surface", &[V::New, V::O(surface), V::Null, V::U(i % 4), V::S(vec![b'n'; 2000])]);
                c.req(layer, "set_size", &[V::U(1 + i), V::U(1 + i)]);
                c.req(layer, "set_keyboard_interactivity", &[V::U(1 + i % 2)]);
                c.req(layer, "set_exclusive_zone", &[V::I(i as i32)]);
                c.req(layer, "set_anchor", &[V::U(i % 16)]);
                c.req(surface, "commit", &[]);
            }
        }),
    ];
    for (what, case) in cases {
        let mut c = Client::connect(&sc);
        let shell = c.bind("zwlr_layer_shell_v1");
        assert_ne!(shell, 0, "no layer-shell offered");
        let compositor = c.bind("wl_compositor");
        let surface = c.req(compositor, "create_surface", &[V::New]);
        case(&mut c, shell, surface, compositor);
        let end = c.roundtrip();
        println!("{what}: {}", end.err().unwrap_or_else(|| "taken".into()));
        std::thread::sleep(Duration::from_millis(100));
        sc.check(what);
        drop(c);
        sc.check(&format!("{what}, and its client leaving"));
    }
    settle(&mut sc);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn dmabufs_that_are_nothing_of_the_kind() {
    let mut sc = Softcore::start("dmabuf");
    let mut first = Client::connect(&sc);
    if first.bind("zwp_linux_dmabuf_v1") == 0 {
        println!("no linux-dmabuf offered (software drawing): nothing to check");
        return;
    }
    const XR24: u32 = u32::from_le_bytes(*b"XR24");
    let cases: &[Case<fn(&mut Client, u32)>] = &[
        ("no planes at all", |c, params| {
            c.req(params, "create_immed", &[V::New, V::I(64), V::I(64), V::U(XR24), V::U(0)]);
        }),
        ("a plane that is plain memory", |c, params| {
            let file = memfd(64 * 64 * 4);
            c.req(params, "add", &[V::H(file.as_raw_fd()), V::U(0), V::U(0), V::U(256), V::U(0), V::U(0)]);
            let buffer = c.req(params, "create_immed", &[V::New, V::I(64), V::I(64), V::U(XR24), V::U(0)]);
            show(c, buffer);
        }),
        ("a plane that is a pipe, with a modifier nobody has", |c, params| {
            let (read, _write) = pipe();
            c.req(params, "add", &[V::H(read.as_raw_fd()), V::U(0), V::U(0), V::U(256), V::U(0xdead_beef), V::U(0xcafe_f00d)]);
            let buffer = c.req(params, "create_immed", &[V::New, V::I(64), V::I(64), V::U(XR24), V::U(0)]);
            show(c, buffer);
        }),
        ("the same plane twice, and plane 200", |c, params| {
            let file = memfd(4096);
            c.req(params, "add", &[V::H(file.as_raw_fd()), V::U(0), V::U(0), V::U(256), V::U(0), V::U(0)]);
            c.req(params, "add", &[V::H(file.as_raw_fd()), V::U(0), V::U(0), V::U(256), V::U(0), V::U(0)]);
            c.req(params, "add", &[V::H(file.as_raw_fd()), V::U(200), V::U(0), V::U(256), V::U(0), V::U(0)]);
        }),
        ("four planes for a format with one, strides and offsets of four billion", |c, params| {
            let file = memfd(4096);
            for plane in 0..4 {
                c.req(params, "add", &[V::H(file.as_raw_fd()), V::U(plane), V::U(u32::MAX), V::U(u32::MAX), V::U(0x00ff_ffff), V::U(u32::MAX)]);
            }
            let buffer = c.req(params, "create_immed", &[V::New, V::I(64), V::I(64), V::U(XR24), V::U(0)]);
            show(c, buffer);
        }),
        ("sizes of zero, below zero and two billion, in a format that isn't one", |c, params| {
            let file = memfd(4096);
            c.req(params, "add", &[V::H(file.as_raw_fd()), V::U(0), V::U(0), V::U(256), V::U(0), V::U(0)]);
            c.req(params, "create", &[V::I(BIG), V::I(BIG), V::U(0), V::U(u32::MAX)]);
            c.req(params, "create", &[V::I(0), V::I(-1), V::U(XR24), V::U(0)]);
        }),
        ("the big-endian flag alone as a format", |c, params| {
            let file = memfd(4096);
            c.req(params, "add", &[V::H(file.as_raw_fd()), V::U(0), V::U(0), V::U(256), V::U(0), V::U(0)]);
            c.req(params, "create", &[V::I(64), V::I(64), V::U(0x8000_0000), V::U(0)]);
        }),
        ("made, then used again", |c, params| {
            let file = memfd(64 * 64 * 4);
            c.req(params, "add", &[V::H(file.as_raw_fd()), V::U(0), V::U(0), V::U(256), V::U(0), V::U(0)]);
            c.req(params, "create", &[V::I(64), V::I(64), V::U(XR24), V::U(0)]);
            c.req(params, "add", &[V::H(file.as_raw_fd()), V::U(1), V::U(0), V::U(256), V::U(0), V::U(0)]);
            c.req(params, "create_immed", &[V::New, V::I(64), V::I(64), V::U(XR24), V::U(0)]);
        }),
    ];
    for (what, case) in cases {
        for size in [64, 0, BIG] {
            let mut c = Client::connect(&sc);
            let dmabuf = c.bind("zwp_linux_dmabuf_v1");
            let params = c.req(dmabuf, "create_params", &[V::New]);
            if size != 64 {
                // The same, but asked the slow way with a size that can't be.
                let file = memfd(4096);
                c.req(params, "add", &[V::H(file.as_raw_fd()), V::U(0), V::U(0), V::U(256), V::U(0), V::U(0)]);
                c.req(params, "create", &[V::I(size), V::I(size), V::U(XR24), V::U(0)]);
            } else {
                case(&mut c, params);
            }
            let end = c.roundtrip();
            println!("{what} ({size}): {}", end.err().unwrap_or_else(|| "taken".into()));
            sc.check(what);
        }
    }
    // Thousands of parameter sets with files in them, never made into anything.
    let mut c = Client::connect(&sc);
    let dmabuf = c.bind("zwp_linux_dmabuf_v1");
    let file = memfd(4096);
    for _ in 0..3000 {
        let params = c.req(dmabuf, "create_params", &[V::New]);
        c.req(params, "add", &[V::H(file.as_raw_fd()), V::U(0), V::U(0), V::U(256), V::U(0), V::U(0)]);
        c.req(dmabuf, "get_default_feedback", &[V::New]);
    }
    println!("3000 parameter sets: {}", c.roundtrip().err().unwrap_or_else(|| "taken".into()));
    sc.check("3000 dmabuf parameter sets left open");
    drop(c);
    settle(&mut sc);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn screen_copies_by_the_thousand() {
    let mut sc = Softcore::start("copy");
    let before = sc.memory();
    let mut c = Client::connect(&sc);
    c.window(200, 200);
    let manager = c.bind("zwlr_screencopy_manager_v1");
    let output = c.bind("wl_output");
    assert_ne!(manager, 0, "no wlr-screencopy offered");
    // Frames asked for and never copied; regions that are nowhere, or wrap around.
    for i in 0..4000 {
        c.req(manager, "capture_output", &[V::New, V::I(i % 2), V::O(output)]);
        if i % 64 == 0 {
            c.pump(0);
        }
    }
    println!("4000 frames: {}", c.roundtrip().err().unwrap_or_else(|| "taken".into()));
    sc.check("4000 screen copies asked for and left");
    for (x, y, w, h) in [(BIG, BIG, BIG, BIG), (i32::MIN, i32::MIN, BIG, BIG), (-1, -1, 0, 0), (0, 0, -5, -5), (BIG - 1, 0, 2, 1), (i32::MIN, 0, i32::MIN, 1), (0, 0, BIG, BIG), (639, 479, BIG, BIG)] {
        c.req(manager, "capture_output_region", &[V::New, V::I(1), V::O(output), V::I(x), V::I(y), V::I(w), V::I(h)]);
    }
    println!("regions: {}", c.roundtrip().err().unwrap_or_else(|| "taken".into()));
    std::thread::sleep(Duration::from_millis(200));
    sc.check("screen copies of regions that are nowhere");
    // Copies into every wrong buffer.
    let wrong: &[Case<fn(&mut Client, i32, i32, i32) -> u32>] = &[
        ("too small", |c, _, _, _| c.buffer(1, 1).0),
        ("the right size in another format", |c, w, h, stride| {
            let shm = shm_of(c);
            let file = memfd((stride * h) as u64);
            let pool = c.req(shm, "create_pool", &[V::New, V::H(file.as_raw_fd()), V::I(stride * h)]);
            c.req(pool, "create_buffer", &[V::New, V::I(0), V::I(w), V::I(h), V::I(stride), V::U(0)])
        }),
        ("a stride far wider than asked", |c, w, h, _| {
            let shm = shm_of(c);
            let stride = w * 4 + 4096;
            let file = memfd((stride * h) as u64);
            let pool = c.req(shm, "create_pool", &[V::New, V::H(file.as_raw_fd()), V::I(stride * h)]);
            c.req(pool, "create_buffer", &[V::New, V::I(0), V::I(w), V::I(h), V::I(stride), V::U(1)])
        }),
        ("destroyed before the copy is made", |c, w, h, _| {
            let (buffer, pool, _) = c.buffer(w, h);
            c.req(pool, "destroy", &[]);
            buffer
        }),
        ("a single-pixel buffer", |c, _, _, _| {
            let single = c.bind("wp_single_pixel_buffer_manager_v1");
            c.req(single, "create_u32_rgba_buffer", &[V::New, V::U(1), V::U(2), V::U(3), V::U(4)])
        }),
    ];
    for (what, make) in wrong {
        let mut c = Client::connect(&sc);
        let manager = c.bind("zwlr_screencopy_manager_v1");
        let output = c.bind("wl_output");
        let frame = c.req(manager, "capture_output", &[V::New, V::I(1), V::O(output)]);
        let events = c.roundtrip().unwrap_or_default();
        let offer = events.iter().find(|e| e.is(frame, "buffer")).expect("no buffer offered for a screen copy");
        let buffer = make(&mut c, offer.uint(1) as i32, offer.uint(2) as i32, offer.uint(3) as i32);
        c.req(frame, if what.len() % 2 == 0 { "copy" } else { "copy_with_damage" }, &[V::O(buffer)]);
        c.req(buffer, "destroy", &[]);
        c.req(frame, "copy", &[V::O(buffer)]);
        println!("a copy into a buffer {what}: {}", c.roundtrip().err().unwrap_or_else(|| "taken".into()));
        std::thread::sleep(Duration::from_millis(150));
        sc.check(&format!("a screen copy into a buffer {what}"));
    }
    // Copies with damage that wait for a change, from clients that then leave or stay.
    let mut waiting = Vec::new();
    for i in 0..200 {
        let mut c = Client::connect(&sc);
        let manager = c.bind("zwlr_screencopy_manager_v1");
        let output = c.bind("wl_output");
        for _ in 0..3 {
            let frame = c.req(manager, "capture_output", &[V::New, V::I(1), V::O(output)]);
            let events = c.roundtrip().unwrap_or_default();
            let Some(offer) = events.iter().find(|e| e.is(frame, "buffer")) else { break };
            let (buffer, _, _) = c.buffer(offer.uint(1) as i32, offer.uint(2) as i32);
            c.req(frame, "copy_with_damage", &[V::O(buffer)]);
        }
        if i % 2 == 0 {
            waiting.push(c);
        }
    }
    sc.check("600 copies waiting for a change");
    drop(waiting);

    // The newer protocol: sessions and frames by the thousand, captured with nothing attached,
    // twice, with the wrong buffer, and with damage outside it.
    let mut c = Client::connect(&sc);
    let sources = c.bind("ext_output_image_capture_source_manager_v1");
    let copies = c.bind("ext_image_copy_capture_manager_v1");
    assert_ne!(copies, 0, "no ext-image-copy-capture offered");
    let output = c.bind("wl_output");
    let seat = c.bind("wl_seat");
    let pointer = c.req(seat, "get_pointer", &[V::New]);
    for i in 0..1500 {
        let source = c.req(sources, "create_source", &[V::New, V::O(output)]);
        let session = c.req(copies, "create_session", &[V::New, V::O(source), V::U(i % 2)]);
        c.req(copies, "create_pointer_cursor_session", &[V::New, V::O(source), V::O(pointer)]);
        if i % 64 == 0 {
            c.pump(0);
        }
        if i % 3 == 0 {
            c.req(session, "destroy", &[]);
            c.req(source, "destroy", &[]);
        }
    }
    println!("1500 capture sessions: {}", c.roundtrip().err().unwrap_or_else(|| "taken".into()));
    sc.check("1500 capture sessions");
    // The pointer's own session, asked for twice: an error for the client, where it used to be
    // the end of Softcore.
    let mut c = Client::connect(&sc);
    let sources = c.bind("ext_output_image_capture_source_manager_v1");
    let copies = c.bind("ext_image_copy_capture_manager_v1");
    let output = c.bind("wl_output");
    let seat = c.bind("wl_seat");
    let pointer = c.req(seat, "get_pointer", &[V::New]);
    let source = c.req(sources, "create_source", &[V::New, V::O(output)]);
    let cursor = c.req(copies, "create_pointer_cursor_session", &[V::New, V::O(source), V::O(pointer)]);
    c.req(cursor, "get_capture_session", &[V::New]);
    c.req(cursor, "get_capture_session", &[V::New]);
    let twice = c.roundtrip().err().unwrap_or_default();
    assert!(twice.contains("get_capture_session sent twice"), "a second pointer capture session wasn't refused: {twice:?}");
    sc.check("a pointer capture session asked for twice");
    let frames: &[Case<fn(&mut Client, u32, i32, i32)>] = &[
        ("captured with nothing attached", |c, frame, _, _| {
            c.req(frame, "capture", &[]);
        }),
        ("captured twice", |c, frame, w, h| {
            let (buffer, _, _) = c.buffer(w, h);
            c.req(frame, "attach_buffer", &[V::O(buffer)]);
            c.req(frame, "capture", &[]);
            c.req(frame, "capture", &[]);
        }),
        ("too small, with damage outside it", |c, frame, _, _| {
            let (buffer, _, _) = c.buffer(1, 1);
            c.req(frame, "attach_buffer", &[V::O(buffer)]);
            c.req(frame, "damage_buffer", &[V::I(-5), V::I(-5), V::I(BIG), V::I(BIG)]);
            c.req(frame, "damage_buffer", &[V::I(BIG), V::I(BIG), V::I(BIG), V::I(BIG)]);
            c.req(frame, "capture", &[]);
        }),
        ("whose buffer is destroyed first", |c, frame, w, h| {
            let (buffer, pool, file) = c.buffer(w, h);
            c.req(frame, "attach_buffer", &[V::O(buffer)]);
            c.req(buffer, "destroy", &[]);
            c.req(pool, "destroy", &[]);
            unsafe { libc::ftruncate(file.as_raw_fd(), 0) };
            c.req(frame, "capture", &[]);
        }),
        ("whose buffer's file is cut to nothing", |c, frame, w, h| {
            let (buffer, _, file) = c.buffer(w, h);
            unsafe { libc::ftruncate(file.as_raw_fd(), 0) };
            c.req(frame, "attach_buffer", &[V::O(buffer)]);
            c.req(frame, "damage_buffer", &[V::I(0), V::I(0), V::I(w), V::I(h)]);
            c.req(frame, "capture", &[]);
        }),
    ];
    for (what, case) in frames {
        let mut c = Client::connect(&sc);
        let sources = c.bind("ext_output_image_capture_source_manager_v1");
        let copies = c.bind("ext_image_copy_capture_manager_v1");
        let output = c.bind("wl_output");
        let source = c.req(sources, "create_source", &[V::New, V::O(output)]);
        let session = c.req(copies, "create_session", &[V::New, V::O(source), V::U(1)]);
        let events = c.roundtrip().unwrap_or_default();
        let (w, h) = events.iter().find(|e| e.is(session, "buffer_size")).map_or((640, 480), |e| (e.uint(0) as i32, e.uint(1) as i32));
        let frame = c.req(session, "create_frame", &[V::New]);
        case(&mut c, frame, w, h);
        c.req(session, "create_frame", &[V::New]);
        println!("a frame {what}: {}", c.roundtrip().err().unwrap_or_else(|| "taken".into()));
        std::thread::sleep(Duration::from_millis(150));
        sc.check(&format!("a capture frame {what}"));
    }
    drop(c);
    settle(&mut sc);
    let after = sc.memory();
    println!("memory: {before} MB before, {after} MB after");
    assert!(after < before + 300, "screen copies left {} MB behind", after - before);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn activation_tokens_by_the_hundred_thousand() {
    let mut sc = Softcore::start("activation");
    let before = sc.memory();
    let mut tokens = Vec::new();
    for round in 0..20 {
        let mut c = Client::connect(&sc);
        let activation = c.bind("xdg_activation_v1");
        let seat = c.bind("wl_seat");
        let (surface, _, _) = c.window(50, 50);
        for i in 0..5000u32 {
            let token = c.req(activation, "get_activation_token", &[V::New]);
            c.req(token, "set_serial", &[V::U(i), V::O(seat)]);
            c.req(token, "set_app_id", &[V::S(vec![b'a'; 1000])]);
            c.req(token, "set_surface", &[V::O(surface)]);
            c.req(token, "commit", &[]);
            if i % 2 == 0 {
                c.req(token, "destroy", &[]);
            }
            if i % 256 == 0 {
                tokens.extend(c.pump(0).iter().filter(|e| e.name == "done" && e.iface == "xdg_activation_token_v1").map(|e| e.text(0)));
            }
        }
        // Tokens that were never given out, and ones that were, used over and over.
        c.req(activation, "activate", &[s(""), V::O(surface)]);
        c.req(activation, "activate", &[V::S(vec![0xff; 3000]), V::O(surface)]);
        for token in tokens.iter().rev().take(50) {
            for _ in 0..20 {
                c.req(activation, "activate", &[s(token), V::O(surface)]);
            }
        }
        match c.roundtrip() {
            Ok(events) => tokens.extend(events.iter().filter(|e| e.name == "done" && e.iface == "xdg_activation_token_v1").map(|e| e.text(0))),
            Err(why) => println!("round {round}: {why}"),
        }
        sc.check("5000 activation tokens");
    }
    // A token committed twice, and one used after its surface is gone.
    let mut c = Client::connect(&sc);
    let activation = c.bind("xdg_activation_v1");
    let (surface, xdg, top) = c.window(50, 50);
    let token = c.req(activation, "get_activation_token", &[V::New]);
    c.req(token, "set_surface", &[V::O(surface)]);
    c.req(top, "destroy", &[]);
    c.req(xdg, "destroy", &[]);
    c.req(surface, "destroy", &[]);
    c.req(token, "commit", &[]);
    c.req(token, "commit", &[]);
    let _ = c.roundtrip();
    sc.check("a token for a surface that is gone, committed twice");
    settle(&mut sc);
    let after = sc.memory();
    println!("memory: {before} MB before, {after} MB after 100000 tokens");
    assert!(after < before + 100, "100000 activation tokens left {} MB behind", after - before);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn a_crowd_of_clients_and_ones_that_never_read() {
    let mut sc = Softcore::start("crowd");
    let before = sc.memory();
    // Three hundred at once, each with a window, half of which then hang up mid-message.
    let mut crowd = Vec::new();
    for i in 0..300 {
        let mut c = Client::connect(&sc);
        if i % 3 == 0 {
            c.window(64, 64);
        }
        crowd.push(c);
    }
    sc.check("300 clients");
    for (i, c) in crowd.iter_mut().enumerate() {
        if i % 2 == 0 {
            // Half a header, then gone.
            c.send(&[1, 0, 0, 0, 0, 0], &[]);
        }
    }
    drop(crowd);
    sc.check("300 clients leaving at once");

    // Clients that ask for everything and read nothing: Softcore must neither wait for them
    // nor keep what it would say to them forever.
    let mut deaf = Vec::new();
    for _ in 0..8 {
        let mut c = Client::connect(&sc);
        let started = Instant::now();
        let mut sent = 0;
        while c.alive() && sent < 400_000 && started.elapsed() < Duration::from_secs(60) {
            // Each of these is answered with the whole list of globals.
            c.raw(1, 1, &c.next.to_ne_bytes(), &[]);
            c.next += 1;
            sent += 1;
        }
        println!("a client that never reads: {sent} registries asked for, then {}", c.dead.clone().unwrap_or_else(|| "still connected".into()));
        deaf.push(c);
        sc.check("a client that never reads its socket");
    }
    let during = sc.memory();
    drop(deaf);
    // A window whose client stops reading while Softcore has plenty to tell it.
    let mut c = Client::connect(&sc);
    let (surface, _, _) = c.window(64, 64);
    let (buffer, _, _file) = c.buffer(64, 64);
    for _ in 0..200_000 {
        c.req(surface, "frame", &[V::New]);
        c.req(surface, "attach", &[V::O(buffer), V::I(0), V::I(0)]);
        c.req(surface, "commit", &[]);
        if !c.alive() {
            break;
        }
    }
    println!("a window that never reads its frame callbacks: {}", c.dead.clone().unwrap_or_else(|| "still connected".into()));
    sc.check("a window that never reads its frame callbacks");
    drop(c);
    settle(&mut sc);
    let after = sc.memory();
    println!("memory: {before} MB before, {during} MB with clients that never read, {after} MB after");
    assert!(during < before + 500 && after < before + 300, "clients that never read cost {} MB, {} MB once gone", during - before, after.saturating_sub(before));
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn more_files_than_a_program_may_open() {
    let mut sc = Softcore::start("files");
    // Every pool hands Softcore a file to keep open. A login allows a program 1024 at once:
    // past that, Softcore couldn't take a new client, open a cursor or start a program.
    let mut hoarders = Vec::new();
    for _ in 0..3 {
        let mut c = Client::connect(&sc);
        let shm = c.bind("wl_shm");
        let file = memfd(4096);
        for i in 0..1500 {
            c.req(shm, "create_pool", &[V::New, V::H(file.as_raw_fd()), V::I(4096)]);
            if i % 100 == 99 {
                let _ = c.roundtrip();
            }
        }
        println!("1500 pools: {}; softcore has {} files open", c.roundtrip().err().unwrap_or_else(|| "taken".into()), sc.files());
        hoarders.push(c);
        sc.check("a client with 1500 pools open");
    }
    let mut allowed = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut allowed) };
    if allowed.rlim_max < 8192 {
        println!("no more than {} files are allowed here: nothing to check", allowed.rlim_max);
        return;
    }
    assert!(sc.files() > 4000, "the pools' files weren't kept: only {} open", sc.files());
    // A window still opens, with a buffer of its own, while they are all held.
    let mut c = Client::connect(&sc);
    c.window(64, 64);
    assert!(c.roundtrip().is_ok(), "no window could be opened while another client held thousands of files");
    drop(hoarders);
    settle(&mut sc);
    assert!(sc.files() < 200, "{} files still open after their clients left", sc.files());
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn messages_that_are_not_messages() {
    let mut sc = Softcore::start("wire");
    let word = |v: u32| v.to_ne_bytes();
    let bodies: Vec<(&str, Vec<u8>)> = vec![
        ("a message shorter than its header", [word(1), word(4 << 16)].concat()),
        ("a message of no length", [word(1), word(0)].concat()),
        ("a length that isn't whole words", [word(1), word(9 << 16), word(0)].concat()),
        ("the longest message there is, with nothing in it", [word(1), word(0xffff << 16)].concat()),
        ("a request to nobody", [word(0), word(8 << 16)].concat()),
        ("a request to an object that was never made", [word(0xdead), word(8 << 16 | 3)].concat()),
        ("a request the object doesn't have", [word(1), word(8 << 16 | 0xffff)].concat()),
        ("a new object numbered zero", [word(1), word(12 << 16), word(0)].concat()),
        ("a new object numbered as the compositor's own", [word(1), word(12 << 16), word(0xff00_0001)].concat()),
        ("an object made twice", [word(1), word(12 << 16 | 1), word(2)].concat()),
        ("a string longer than its message", [word(2), word(24 << 16), word(1), word(0xffff_fff0), word(0), word(3)].concat()),
        ("a string with no end", [word(2), word(28 << 16), word(1), word(4), *b"abcd", word(1), word(9)].concat()),
        ("an array longer than its message", [word(1), word(16 << 16 | 1), word(50), word(u32::MAX)].concat()),
        ("noise", (0..4096u32).flat_map(|i| word(i.wrapping_mul(2_654_435_761))).collect()),
    ];
    for (what, bytes) in &bodies {
        let mut c = Client::connect(&sc);
        c.send(bytes, &[]);
        println!("{what}: {}", c.roundtrip_within(3).err().unwrap_or_else(|| "taken".into()));
        sc.check(what);
    }
    // Files where none are asked for, by the hundred, and none where one is.
    let mut c = Client::connect(&sc);
    let file = memfd(16);
    for _ in 0..200 {
        c.raw(1, 0, &c.next.to_ne_bytes(), &[file.as_raw_fd(); 28]);
        c.next += 1;
    }
    println!("5600 files nobody asked for: {}", c.roundtrip_within(3).err().unwrap_or_else(|| "taken".into()));
    sc.check("files sent where none are asked for");
    let mut c = Client::connect(&sc);
    let shm = c.bind("wl_shm");
    c.raw(shm, 0, &[word(c.next), word(4096)].concat(), &[]);
    println!("a pool with no file: {}", c.roundtrip_within(3).err().unwrap_or_else(|| "taken".into()));
    sc.check("a pool with no file sent");
    // A request sent a byte at a time, and one left unfinished for good.
    let mut c = Client::connect(&sc);
    let callback = c.fresh("wl_callback", 1);
    for byte in [word(1), word(12 << 16), word(callback)].concat() {
        c.send(&[byte], &[]);
    }
    let slow = c.pump(5000);
    assert!(slow.iter().any(|e| e.name == "done"), "a request sent a byte at a time went unanswered");
    c.send(&[1, 0, 0], &[]);
    sc.check("a request left unfinished");
    settle(&mut sc);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn input_made_up_by_a_client() {
    let mut sc = Softcore::start("input");
    let mut c = Client::connect(&sc);
    c.window(100, 100);
    let seat = c.bind("wl_seat");
    let keyboards = c.bind("zwp_virtual_keyboard_manager_v1");
    let pointers = c.bind("zwlr_virtual_pointer_manager_v1");
    assert!(keyboards != 0 && pointers != 0, "no virtual keyboard or pointer offered");
    // Keys before any keymap; keymaps that are a pipe, empty, cut short or not a keymap.
    for what in ["none", "pipe", "empty", "cut", "noise", "huge"] {
        let mut c = Client::connect(&sc);
        let seat = c.bind("wl_seat");
        let keyboards = c.bind("zwp_virtual_keyboard_manager_v1");
        let keyboard = c.req(keyboards, "create_virtual_keyboard", &[V::O(seat), V::New]);
        let (read, _write) = pipe();
        let file = memfd(if what == "empty" { 0 } else { 4096 });
        match what {
            "none" => {}
            "pipe" => {
                c.req(keyboard, "keymap", &[V::U(1), V::H(read.as_raw_fd()), V::U(4096)]);
            }
            "cut" => {
                c.req(keyboard, "keymap", &[V::U(1), V::H(file.as_raw_fd()), V::U(4096)]);
                unsafe { libc::ftruncate(file.as_raw_fd(), 0) };
            }
            "huge" => {
                c.req(keyboard, "keymap", &[V::U(1), V::H(file.as_raw_fd()), V::U(u32::MAX)]);
            }
            _ => {
                c.req(keyboard, "keymap", &[V::U(if what == "noise" { 77 } else { 1 }), V::H(file.as_raw_fd()), V::U(4096)]);
            }
        }
        for key in [0, 1, 30, 255, 767, 768, u32::MAX] {
            c.req(keyboard, "key", &[V::U(0), V::U(key), V::U(1)]);
            c.req(keyboard, "key", &[V::U(0), V::U(key), V::U(7)]);
            c.req(keyboard, "key", &[V::U(0), V::U(key), V::U(0)]);
            c.req(keyboard, "modifiers", &[V::U(u32::MAX), V::U(u32::MAX), V::U(u32::MAX), V::U(u32::MAX)]);
        }
        println!("a keyboard with a keymap that is {what}: {}", c.roundtrip().err().unwrap_or_else(|| "taken".into()));
        sc.check(&format!("a virtual keyboard whose keymap is {what}"));
    }
    // A pointer sent everywhere and nowhere.
    let pointer = c.req(pointers, "create_virtual_pointer", &[V::O(seat), V::New]);
    for (x, y, across, down) in [(0, 0, 0, 0), (1, 1, 0, 1), (u32::MAX, u32::MAX, 1, 1), (5, 5, u32::MAX, u32::MAX), (u32::MAX, 0, u32::MAX, 0)] {
        c.req(pointer, "motion_absolute", &[V::U(0), V::U(x), V::U(y), V::U(across), V::U(down)]);
        c.req(pointer, "frame", &[]);
    }
    for v in [BIG, i32::MIN, 0, -1] {
        c.req(pointer, "motion", &[V::U(0), V::I(v), V::I(v)]);
        c.req(pointer, "axis", &[V::U(0), V::U(0), V::I(v)]);
        c.req(pointer, "axis", &[V::U(0), V::U(1), V::I(v)]);
        c.req(pointer, "axis_discrete", &[V::U(0), V::U(0), V::I(v), V::I(v)]);
        c.req(pointer, "axis_stop", &[V::U(0), V::U(1)]);
        c.req(pointer, "frame", &[]);
    }
    for button in [0, 0x110, 0x111, u32::MAX] {
        for _ in 0..3 {
            c.req(pointer, "button", &[V::U(0), V::U(button), V::U(1)]);
            c.req(pointer, "frame", &[]);
        }
        c.req(pointer, "button", &[V::U(0), V::U(button), V::U(0)]);
        c.req(pointer, "frame", &[]);
    }
    println!("a pointer sent everywhere: {}", c.roundtrip().err().unwrap_or_else(|| "taken".into()));
    sc.check("a virtual pointer sent everywhere");
    // Buttons held down by a client that then leaves, and a window dragged by one.
    let mut c = Client::connect(&sc);
    let (_, _, top) = c.window(100, 100);
    let seat = c.bind("wl_seat");
    let pointers = c.bind("zwlr_virtual_pointer_manager_v1");
    let pointer = c.req(pointers, "create_virtual_pointer", &[V::O(seat), V::New]);
    c.req(seat, "get_pointer", &[V::New]);
    c.req(pointer, "motion_absolute", &[V::U(0), V::U(320), V::U(240), V::U(640), V::U(480)]);
    c.req(pointer, "frame", &[]);
    c.req(pointer, "button", &[V::U(0), V::U(0x110), V::U(1)]);
    c.req(pointer, "frame", &[]);
    let events = c.roundtrip().unwrap_or_default();
    if let Some(press) = events.iter().rfind(|e| e.iface == "wl_pointer" && e.name == "button") {
        c.req(top, "move", &[V::O(seat), V::U(press.uint(0))]);
        c.req(top, "resize", &[V::O(seat), V::U(press.uint(0)), V::U(10)]);
    }
    c.req(pointer, "motion", &[V::U(0), V::I(BIG), V::I(BIG)]);
    c.req(pointer, "frame", &[]);
    let _ = c.roundtrip();
    drop(c);
    sc.check("a window dragged by a client that then left");
    settle(&mut sc);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn input_settings_changed_under_clients() {
    let mut sc = Softcore::start("input-settings");
    let settings = sc.runtime.join("settings");
    let write = |extra: &str| std::fs::write(&settings, format!("# kept as written\nxwayland = false\ndefault_binds = false\nsomething_newer = 3\n{extra}")).unwrap();
    let mut c = Client::connect(&sc);
    c.window(640, 480);
    let seat = c.bind("wl_seat");
    c.req(seat, "get_pointer", &[V::New]);
    c.req(seat, "get_keyboard", &[V::New]);
    let pointers = c.bind("zwlr_virtual_pointer_manager_v1");
    let pointer = c.req(pointers, "create_virtual_pointer", &[V::O(seat), V::New]);
    c.req(pointer, "motion_absolute", &[V::U(0), V::U(320), V::U(240), V::U(640), V::U(480)]);
    c.req(pointer, "frame", &[]);
    let _ = c.roundtrip();
    // One click of a wheel over the window: how far it is told to scroll, and in 120ths of a click.
    let click = |c: &mut Client| {
        c.req(pointer, "motion_absolute", &[V::U(0), V::U(320), V::U(240), V::U(640), V::U(480)]);
        c.req(pointer, "frame", &[]);
        c.req(pointer, "axis_source", &[V::U(0)]);
        c.req(pointer, "axis_discrete", &[V::U(0), V::U(0), V::I(15 * 256), V::I(1)]);
        c.req(pointer, "frame", &[]);
        let events = c.roundtrip().unwrap();
        let value = events.iter().rfind(|e| e.iface == "wl_pointer" && e.name == "axis" && e.uint(1) == 0).map(|e| e.uint(2) as i32);
        let v120 = events.iter().rfind(|e| e.iface == "wl_pointer" && e.name == "axis_value120" && e.uint(0) == 0).map(|e| e.uint(1) as i32);
        value.zip(v120)
    };
    let until = |what: &str, done: &mut dyn FnMut() -> bool| {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !done() {
            assert!(Instant::now() < deadline, "never happened: {what}");
            std::thread::sleep(Duration::from_millis(100));
        }
    };
    let mut usual = None;
    until("a wheel's click reaching the window", &mut || {
        usual = click(&mut c);
        usual.is_some()
    });
    let usual = usual.unwrap();
    assert_eq!(usual.1, 120, "one click at the usual speed");
    write("scroll_speed=2\n");
    until("the wheel going twice as far", &mut || click(&mut c) == Some((usual.0 * 2, 240)));
    write("scroll_speed=0.25\n");
    until("the wheel going a quarter as far", &mut || click(&mut c).is_some_and(|c| c.1 == 30));
    // Values out of range are refused and said; once they're put right the wheel is back to
    // the usual speed.
    write("scroll_speed=9\nmouse_speed=NaN\nclick_method=corners\n");
    std::thread::sleep(Duration::from_millis(1500));
    sc.check("input settings out of range");
    write("");
    until("the usual speed after the file was put right", &mut || click(&mut c) == Some(usual));
    let text = std::fs::read_to_string(&settings).unwrap();
    assert!(text.starts_with("# kept as written\n") && text.contains("something_newer = 3"), "the file was rewritten: {text}");

    // Middle-click paste off: a selection an app makes for it is taken back.
    let manager = c.bind("zwp_primary_selection_device_manager_v1");
    let device = c.req(manager, "get_device", &[V::New, V::O(seat)]);
    let offer = |c: &mut Client| {
        let source = c.req(manager, "create_source", &[V::New]);
        c.req(source, "offer", &[s("text/plain;charset=utf-8")]);
        c.req(device, "set_selection", &[V::O(source), V::U(0)]);
        source
    };
    let cancelled = |c: &mut Client, source: u32| {
        let mut events = c.roundtrip().unwrap();
        events.extend(c.pump(300));
        events.extend(c.roundtrip().unwrap());
        events.iter().any(|e| e.is(source, "cancelled"))
    };
    write("middle_click_paste=false\n");
    until("a new selection taken back", &mut || {
        let source = offer(&mut c);
        cancelled(&mut c, source)
    });
    write("middle_click_paste=true\n");
    std::thread::sleep(Duration::from_millis(1500));
    let kept = offer(&mut c);
    assert!(!cancelled(&mut c, kept), "a selection was taken back with middle-click paste on");
    // Turned off while one is there: it goes at once.
    write("middle_click_paste=false\n");
    until("the selection there taken back", &mut || cancelled(&mut c, kept));
    sc.check("middle-click paste turned on and off");

    // Num Lock: on when asked for, and off again when it no longer is.
    let num_lock = |c: &mut Client| c.roundtrip().unwrap().iter().rfind(|e| e.iface == "wl_keyboard" && e.name == "modifiers").map(|e| e.uint(3) & 16 != 0);
    write("numlock=true\n");
    until("Num Lock on", &mut || num_lock(&mut c) == Some(true));
    write("");
    until("Num Lock off", &mut || num_lock(&mut c) == Some(false));
    sc.check("Num Lock turned on and off");

    // A layout for each window: one switched in this window stays with it, and a new window
    // starts on the first.
    let socket = std::fs::read_dir(&sc.runtime).unwrap().filter_map(Result::ok).map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "sock")).expect("softcore's socket");
    let next_layout = || assert!(Command::new(env!("CARGO_BIN_EXE_softcore")).args(["msg", "keyboard-layout", "next"]).env("SOFTCORE_SOCKET", &socket).stdout(Stdio::null()).status().unwrap().success());
    let group = |c: &mut Client| c.roundtrip().unwrap().iter().rfind(|e| e.iface == "wl_keyboard" && e.name == "modifiers").map(|e| e.uint(4));
    write("xkb_layout=us,de\nlayout_per_window=true\n");
    std::thread::sleep(Duration::from_millis(1500));
    let _ = c.roundtrip();
    next_layout();
    until("the second layout in the first window", &mut || group(&mut c) == Some(1));
    let mut other = Client::connect(&sc);
    other.window(320, 240);
    let other_seat = other.bind("wl_seat");
    other.req(other_seat, "get_keyboard", &[V::New]);
    until("a new window on the first layout", &mut || group(&mut other) == Some(0));
    drop(other);
    until("the first window back on its own layout", &mut || group(&mut c) == Some(1));
    sc.check("a layout for each window");
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn surfaces_scaled_stretched_and_nested_beyond_reason() {
    let mut sc = Softcore::start("surface");
    let cases: &[Case<fn(&mut Client)>] = &[
        ("a buffer scale of zero, below zero and of two billion", |c| {
            let (surface, _, _) = c.window(64, 64);
            for scale in [BIG, 1000, 3, 0, -1] {
                c.req(surface, "set_buffer_scale", &[V::I(scale)]);
                c.req(surface, "commit", &[]);
                let _ = c.roundtrip();
            }
        }),
        ("a transform that doesn't exist", |c| {
            let (surface, _, _) = c.window(64, 64);
            for t in [7, 8, -1, BIG] {
                c.req(surface, "set_buffer_transform", &[V::I(t)]);
                c.req(surface, "commit", &[]);
            }
        }),
        ("one pixel stretched to two billion, and a window drawn that size", |c| {
            let (surface, _, _) = c.window(64, 64);
            let viewporter = c.bind("wp_viewporter");
            let viewport = c.req(viewporter, "get_viewport", &[V::New, V::O(surface)]);
            let single = c.bind("wp_single_pixel_buffer_manager_v1");
            let pixel = c.req(single, "create_u32_rgba_buffer", &[V::New, V::U(u32::MAX), V::U(0), V::U(0), V::U(u32::MAX)]);
            c.req(surface, "attach", &[V::O(pixel), V::I(0), V::I(0)]);
            for size in [100_000, 1 << 24, BIG] {
                c.req(viewport, "set_destination", &[V::I(size), V::I(size)]);
                c.req(surface, "damage", &[V::I(i32::MIN), V::I(i32::MIN), V::I(BIG), V::I(BIG)]);
                c.req(surface, "commit", &[]);
                let _ = c.roundtrip();
                std::thread::sleep(Duration::from_millis(200));
            }
        }),
        ("a source rectangle outside its buffer, and of no size", |c| {
            let (surface, _, _) = c.window(64, 64);
            let viewporter = c.bind("wp_viewporter");
            let viewport = c.req(viewporter, "get_viewport", &[V::New, V::O(surface)]);
            for (x, y, w, h) in [(0, 0, 1, 1), (BIG, BIG, BIG, BIG), (-256, -256, 256, 256), (0, 0, 0, 0), (0, 0, 64 * 256, 64 * 256 + 1)] {
                c.req(viewport, "set_source", &[V::I(x), V::I(y), V::I(w), V::I(h)]);
                c.req(viewport, "set_destination", &[V::I(1), V::I(BIG)]);
                c.req(surface, "commit", &[]);
            }
        }),
        ("damage and regions that wrap around", |c| {
            let (surface, _, _) = c.window(64, 64);
            let compositor = c.bind("wl_compositor");
            let region = c.req(compositor, "create_region", &[V::New]);
            for (x, y, w, h) in [(BIG, BIG, BIG, BIG), (i32::MIN, i32::MIN, BIG, BIG), (-1, -1, -1, -1), (i32::MIN, 0, i32::MIN, i32::MIN), (BIG - 1, BIG - 1, 2, 2)] {
                c.req(region, "add", &[V::I(x), V::I(y), V::I(w), V::I(h)]);
                c.req(region, "subtract", &[V::I(y), V::I(x), V::I(h), V::I(w)]);
                c.req(surface, "damage", &[V::I(x), V::I(y), V::I(w), V::I(h)]);
                c.req(surface, "damage_buffer", &[V::I(x), V::I(y), V::I(w), V::I(h)]);
                c.req(surface, "set_input_region", &[V::O(region)]);
                c.req(surface, "set_opaque_region", &[V::O(region)]);
                c.req(surface, "offset", &[V::I(x), V::I(y)]);
                c.req(surface, "commit", &[]);
                let _ = c.roundtrip();
            }
        }),
        ("a region of twenty thousand rectangles", |c| {
            let (surface, _, _) = c.window(64, 64);
            let compositor = c.bind("wl_compositor");
            let region = c.req(compositor, "create_region", &[V::New]);
            for i in 0..20_000 {
                c.req(region, "add", &[V::I(i % 640), V::I(i / 640), V::I(1), V::I(1)]);
                c.req(surface, "damage_buffer", &[V::I(i % 64), V::I(i % 61), V::I(1), V::I(1)]);
            }
            c.req(surface, "set_input_region", &[V::O(region)]);
            c.req(surface, "set_opaque_region", &[V::O(region)]);
            let (buffer, _, _) = c.buffer(64, 64);
            c.req(surface, "attach", &[V::O(buffer), V::I(0), V::I(0)]);
            c.req(surface, "commit", &[]);
        }),
        ("surfaces inside surfaces, three thousand deep", |c| {
            let (root, _, _) = c.window(64, 64);
            let compositor = c.bind("wl_compositor");
            let sub = c.bind("wl_subcompositor");
            let (buffer, _, _) = c.buffer(8, 8);
            let mut parent = root;
            let mut all = vec![root];
            for _ in 0..3000 {
                let child = c.req(compositor, "create_surface", &[V::New]);
                let role = c.req(sub, "get_subsurface", &[V::New, V::O(child), V::O(parent)]);
                c.req(role, "set_position", &[V::I(BIG), V::I(i32::MIN)]);
                c.req(role, "set_desync", &[]);
                c.req(child, "attach", &[V::O(buffer), V::I(0), V::I(0)]);
                c.req(child, "commit", &[]);
                all.push(child);
                parent = child;
            }
            for surface in all.iter().rev() {
                c.req(*surface, "commit", &[]);
            }
            let _ = c.roundtrip();
            std::thread::sleep(Duration::from_millis(300));
        }),
        ("three thousand surfaces side by side in one window", |c| {
            let (root, _, _) = c.window(64, 64);
            let compositor = c.bind("wl_compositor");
            let sub = c.bind("wl_subcompositor");
            let (buffer, _, _) = c.buffer(8, 8);
            for i in 0..3000 {
                let child = c.req(compositor, "create_surface", &[V::New]);
                let role = c.req(sub, "get_subsurface", &[V::New, V::O(child), V::O(root)]);
                c.req(role, "set_position", &[V::I(i % 64), V::I(i / 64)]);
                c.req(role, "place_below", &[V::O(root)]);
                c.req(child, "attach", &[V::O(buffer), V::I(0), V::I(0)]);
                c.req(child, "commit", &[]);
            }
            c.req(root, "commit", &[]);
            let _ = c.roundtrip();
            std::thread::sleep(Duration::from_millis(300));
        }),
        ("surfaces that are each other's children", |c| {
            let (root, _, _) = c.window(64, 64);
            let compositor = c.bind("wl_compositor");
            let sub = c.bind("wl_subcompositor");
            let a = c.req(compositor, "create_surface", &[V::New]);
            let b = c.req(compositor, "create_surface", &[V::New]);
            c.req(sub, "get_subsurface", &[V::New, V::O(a), V::O(root)]);
            c.req(sub, "get_subsurface", &[V::New, V::O(b), V::O(a)]);
            c.req(sub, "get_subsurface", &[V::New, V::O(root), V::O(b)]);
            c.req(root, "commit", &[]);
        }),
        ("a surface placed above and below itself", |c| {
            let (root, _, _) = c.window(64, 64);
            let compositor = c.bind("wl_compositor");
            let sub = c.bind("wl_subcompositor");
            let child = c.req(compositor, "create_surface", &[V::New]);
            let role = c.req(sub, "get_subsurface", &[V::New, V::O(child), V::O(root)]);
            c.req(role, "place_above", &[V::O(child)]);
            c.req(role, "place_below", &[V::O(child)]);
        }),
        ("a window as large as a texture can be", |c| {
            let compositor = c.bind("wl_compositor");
            let _ = compositor;
            let (buffer, _, _) = c.buffer(8192, 4096);
            show(c, buffer);
            let (wide, _, _) = c.buffer(16384, 16);
            show(c, wide);
            let (wider, _, _) = c.buffer(60_000, 4);
            show(c, wider);
            std::thread::sleep(Duration::from_millis(300));
        }),
    ];
    for (what, case) in cases {
        let mut c = Client::connect(&sc);
        case(&mut c);
        let end = c.roundtrip();
        println!("{what}: {}", end.err().unwrap_or_else(|| "taken".into()));
        std::thread::sleep(Duration::from_millis(200));
        sc.check(what);
        drop(c);
        sc.check(&format!("{what}, and its client leaving"));
    }
    settle(&mut sc);
}

// ---------------------------------------------------------------------------------------
// Fuzzing: requests written at random from the protocols' descriptions.

/// Requests the fuzz leaves alone unless told to do everything: they turn the display off or
/// lock it for every client after, so little else would be reached.
const DRASTIC: &[(&str, &str)] = &[("ext_session_lock_manager_v1", "lock"), ("zwlr_output_power_v1", "set_mode"), ("zwlr_output_configuration_v1", "apply"), ("wp_security_context_v1", "commit")];

struct Fuzz {
    rng: Rng,
    /// Serials, strings and sizes the compositor sent, to send back.
    serials: Vec<u32>,
    words: Vec<Vec<u8>>,
    everything: bool,
    /// How many arguments in a hundred are far out of range, or the wrong object.
    wild: usize,
    sent: u64,
    errors: BTreeMap<String, u32>,
}

impl Fuzz {
    fn number(&mut self, wild: bool) -> i32 {
        if wild {
            let pick = self.rng.pick(&[0, -1, 1, i32::MIN, BIG, BIG - 1, 0x7fff_fff0u32 as i32, 65_536, 1 << 24, -65_536, 0x8000_0000u32 as i32]);
            if self.rng.chance(20) { self.rng.next() as i32 } else { pick }
        } else if !self.serials.is_empty() && self.rng.chance(40) {
            let i = self.rng.below(self.serials.len());
            self.serials[self.serials.len() - 1 - i.min(self.serials.len() - 1) / 4] as i32
        } else {
            self.rng.pick(&[0, 1, 2, 3, 4, 8, 15, 16, 32, 64, 100, 128, 256, 480, 640, 1024])
        }
    }

    /// One request on one object, written from its description. None when the object has
    /// nothing to ask, or the request needs an object this client hasn't got.
    fn request(&mut self, c: &mut Client, obj: u32, files: &mut Vec<OwnedFd>) -> Option<(&'static str, Vec<V>)> {
        let (iface, version) = c.objects.get(&obj).map(|o| (o.iface, o.version))?;
        let requests = &protocols()[iface].requests;
        let able: Vec<&Msg> = requests.iter().filter(|m| m.since <= version && (self.everything || !DRASTIC.contains(&(iface, m.name)))).collect();
        if able.is_empty() {
            return None;
        }
        let mut msg = able[self.rng.below(able.len())];
        // Objects mostly live long enough to be used.
        if msg.destructor && !self.rng.chance(15) {
            msg = able[self.rng.below(able.len())];
        }
        if iface == "wl_registry" || (iface == "wl_display" && msg.name == "get_registry") {
            return None;
        }
        let mut args = Vec::new();
        for arg in &msg.args {
            let wild = self.rng.chance(self.wild);
            args.push(match arg.kind {
                b'i' | b'u' | b'f' => {
                    let v = self.number(wild);
                    if arg.kind == b'u' { V::U(v as u32) } else { V::I(if arg.kind == b'f' && !wild { v * 256 } else { v }) }
                }
                b's' => {
                    if arg.nullable && self.rng.chance(20) {
                        V::Null
                    } else if wild {
                        V::S(match self.rng.below(4) {
                            0 => Vec::new(),
                            1 => vec![b'A'; 3000],
                            2 => vec![0xff, 0xfe, 0x00, 0x80],
                            _ => (0..self.rng.below(64)).map(|_| self.rng.next() as u8).collect(),
                        })
                    } else if !self.words.is_empty() && self.rng.chance(60) {
                        V::S(self.words[self.rng.below(self.words.len())].clone())
                    } else {
                        s(self.rng.pick(&["fuzz", "text/plain", "text/plain;charset=utf-8", "hostile", "left_ptr", "headless"]))
                    }
                }
                b'a' => V::A((0..self.rng.pick(&[0, 4, 8, 16, 3, 64, 400])).map(|_| self.rng.next() as u8).collect()),
                b'h' => {
                    let file = match self.rng.below(if wild { 6 } else { 2 }) {
                        0 => memfd(1 << 20),
                        1 => memfd(4096),
                        2 => memfd(0),
                        3 => pipe().0,
                        4 => pipe().1,
                        _ => OwnedFd::from(std::fs::File::open("/dev/null").unwrap()),
                    };
                    files.push(file);
                    V::H(files.last().unwrap().as_raw_fd())
                }
                b'o' => {
                    if arg.nullable && self.rng.chance(25) {
                        V::Null
                    } else if wild {
                        // Another kind of object, one that is gone, or none.
                        let ids: Vec<u32> = c.objects.keys().copied().collect();
                        V::O(match self.rng.below(3) {
                            0 => ids[self.rng.below(ids.len())],
                            1 => c.next.saturating_sub(1 + self.rng.below(50) as u32),
                            _ => 0,
                        })
                    } else {
                        let fits: Vec<u32> = c.objects.iter().filter(|(_, o)| !o.dead && (arg.iface.is_empty() || o.iface == arg.iface)).map(|(id, _)| *id).collect();
                        if fits.is_empty() {
                            return None;
                        }
                        // The newest ones most often.
                        let back = self.rng.below(fits.len()).min(self.rng.below(fits.len()));
                        V::O(fits[fits.len() - 1 - back])
                    }
                }
                _ => {
                    if arg.iface.is_empty() {
                        return None;
                    }
                    V::New
                }
            });
        }
        Some((msg.name, args))
    }

    /// One client's life: it binds what is offered, opens a window and a panel, and then asks
    /// for things at random until Softcore closes the connection or its turn is up.
    fn session(&mut self, sc: &Softcore, requests: usize) {
        let mut c = Client::connect(sc);
        for (_, interface, _) in c.globals.clone() {
            if protocols().contains_key(interface.as_str()) && self.rng.chance(85) {
                c.bind(&interface);
            }
        }
        if self.rng.chance(70) {
            c.window(self.rng.pick(&[1, 64, 300]), self.rng.pick(&[1, 64, 300]));
        }
        let mut kept: Vec<OwnedFd> = Vec::new();
        for i in 0..requests {
            if !c.alive() {
                break;
            }
            let ids: Vec<u32> = c.objects.iter().filter(|(_, o)| !o.dead || self.rng.chance(2)).map(|(id, _)| *id).collect();
            // The newest objects most often, so what was just made gets used.
            let obj = if self.rng.chance(50) { ids[ids.len() - 1 - self.rng.below(ids.len().min(12))] } else { ids[self.rng.below(ids.len())] };
            let mut files = Vec::new();
            let Some((name, args)) = self.request(&mut c, obj, &mut files) else { continue };
            c.req(obj, name, &args);
            self.sent += 1;
            // Some files stay open on this side, as a program that is still using them would.
            if self.rng.chance(10) {
                kept.append(&mut files);
            }
            if i % 8 == 7 || self.rng.chance(10) {
                self.answer(&mut c, 0);
            }
            if self.rng.chance(1) {
                // Whatever is on its way, garbled.
                let noise: Vec<u8> = (0..self.rng.below(40)).map(|_| self.rng.next() as u8).collect();
                c.send(&noise, &[]);
            }
        }
        if c.alive() {
            self.answer(&mut c, 50);
        }
        if let Some(why) = &c.dead {
            let short: String = why.rsplit("): ").next().unwrap_or_default().chars().filter(|ch| !ch.is_ascii_digit()).take(70).collect();
            *self.errors.entry(short).or_default() += 1;
        }
        // Half leave cleanly; half are cut off with everything still open.
        if self.rng.chance(50) && c.alive() {
            let ids: Vec<u32> = c.objects.iter().filter(|(id, o)| !o.dead && **id > 1).map(|(id, _)| *id).collect();
            for id in ids.iter().rev() {
                let Some(iface) = c.objects.get(id).map(|o| o.iface) else { continue };
                if let Some(d) = protocols()[iface].requests.iter().find(|m| m.destructor && m.args.is_empty()) {
                    c.req(*id, d.name, &[]);
                }
            }
            let _ = c.pump(20);
        }
    }

    /// Read what Softcore sent, remember what can be sent back, and answer configures as a
    /// real client would, so windows and panels get as far as being drawn.
    fn answer(&mut self, c: &mut Client, wait: i32) {
        for e in c.pump(wait) {
            for arg in &e.args {
                match arg {
                    V::S(text) if !text.is_empty() && text.len() < 200 && self.words.len() < 400 => self.words.push(text.clone()),
                    _ => {}
                }
            }
            let serial = matches!(e.name, "configure" | "enter" | "button" | "key" | "ping" | "done" | "serial" | "leave" | "selection").then(|| e.args.first()).flatten();
            if let Some(V::U(serial)) = serial {
                self.serials.push(*serial);
                if self.serials.len() > 64 {
                    self.serials.remove(0);
                }
            }
            if self.rng.chance(15) {
                continue;
            }
            match (e.iface, e.name) {
                ("xdg_surface", "configure") | ("zwlr_layer_surface_v1", "configure") => {
                    c.req(e.obj, "ack_configure", &[V::U(e.uint(0))]);
                }
                ("xdg_wm_base", "ping") => {
                    c.req(e.obj, "pong", &[V::U(e.uint(0))]);
                }
                ("zwlr_screencopy_frame_v1", "buffer") if self.rng.chance(60) => {
                    let (buffer, _, _) = c.buffer((e.uint(1) as i32).min(4096), (e.uint(2) as i32).min(4096));
                    c.req(e.obj, if self.rng.chance(50) { "copy" } else { "copy_with_damage" }, &[V::O(buffer)]);
                }
                _ => {}
            }
        }
    }
}

fn fuzz(tag: &str, everything: bool) {
    let seed = std::env::var("HOSTILE_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64 | 1);
    let rounds: usize = std::env::var("HOSTILE_ROUNDS").ok().and_then(|s| s.parse().ok()).unwrap_or(300);
    println!("HOSTILE_SEED={seed} HOSTILE_ROUNDS={rounds}");
    let mut sc = Softcore::start(tag);
    let before = sc.memory();
    // HOSTILE_SESSION=N runs the one session a failure named.
    let only: Option<u64> = std::env::var("HOSTILE_SESSION").ok().and_then(|s| s.parse().ok());
    let rounds = if only.is_some() { 1 } else { rounds };
    let mut fuzz = Fuzz { rng: Rng(seed | 1), serials: Vec::new(), words: Vec::new(), everything, wild: 1, sent: 0, errors: BTreeMap::new() };
    for round in 0..rounds {
        // Each session's own seed, so one that brings Softcore down can be told apart.
        let session = only.unwrap_or(fuzz.rng.next() | 1);
        fuzz.rng = Rng(session);
        fuzz.wild = fuzz.rng.pick(&[0, 1, 1, 4]);
        let requests = fuzz.rng.pick(&[20, 100, 400, 1500]);
        fuzz.session(&sc, requests);
        if round % 2000 == 1999 {
            println!("after {} sessions: {} MB, {} files open", round + 1, sc.memory(), sc.files());
        }
        sc.check(&format!("fuzz session {round} of HOSTILE_SEED={seed} (the session alone: HOSTILE_SESSION={session})"));
    }
    settle(&mut sc);
    let after = sc.memory();
    println!("{} requests in {rounds} sessions; memory {before} MB before, {after} MB after; {} files open", fuzz.sent, sc.files());
    for (why, count) in &fuzz.errors {
        println!("{count:6}  {why}");
    }
    assert!(after < before + 400, "the fuzz left {} MB behind", after - before);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn fuzz_requests_at_random() {
    fuzz("fuzz", false);
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn fuzz_requests_at_random_with_the_drastic_ones() {
    fuzz("fuzz-all", true);
}

#[test]
fn the_protocol_table_reads() {
    let table = protocols();
    assert!(table["wl_surface"].requests.iter().any(|m| m.name == "commit" && m.args.is_empty()));
    let bind = &table["wl_registry"].requests[0];
    assert!(bind.args.len() == 2 && bind.args[1].kind == b'n' && bind.args[1].iface.is_empty());
    let attach = table["wl_surface"].requests.iter().find(|m| m.name == "attach").unwrap();
    assert!(attach.args[0].nullable && attach.args[0].iface == "wl_buffer");
    assert!(table["xdg_toplevel"].requests[0].destructor);
}
