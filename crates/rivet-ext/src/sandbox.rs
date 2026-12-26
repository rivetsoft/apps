//! The sandbox a plugin's program runs in on Linux (docs/extensions.md, Permissions and
//! sandboxing). It sees the system's programs and libraries, its own folder (read-only), a
//! temporary folder of its own and the files its calls name, and none of the rest of the person's
//! home; it reaches the network only with `permissions=network`. bubblewrap draws that when it's
//! installed and works here; Landlock, in the kernel since 5.13, is the fallback with no extra
//! program (it can't hide the network before kernel 6.7, and holds TCP only). With neither, a
//! plugin's program runs only once the person allows it to run without one.
//!
//! Its environment is the system's few (`PATH`, `HOME`, the language) and the plugin's own, so
//! nothing the app was started with (a token, a key) reaches it.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use crate::manifest::{Manifest, Permission};

/// What holds a plugin's program here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Bubblewrap,
    /// Landlock, with the kernel's ABI version.
    Landlock(i32),
    /// Nothing: the program runs as the person, once they allow it.
    None,
}

/// A path a call names, and whether the plugin may change it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    pub path: PathBuf,
    pub write: bool,
}

impl Grant {
    /// True when `g` is already reachable through `self`.
    pub fn covers(&self, g: &Grant) -> bool {
        g.path.starts_with(&self.path) && (self.write || !g.write)
    }
}

/// The sandbox here, looked for once. `RIVET_PLUGINS_SANDBOX=bubblewrap`, `landlock` or `none`
/// picks one, for trying a plugin under each.
pub fn here() -> Kind {
    static HERE: OnceLock<Kind> = OnceLock::new();
    *HERE.get_or_init(|| match std::env::var("RIVET_PLUGINS_SANDBOX").as_deref() {
        Ok("bubblewrap") => Kind::Bubblewrap,
        Ok("landlock") => Kind::Landlock(landlock_abi().unwrap_or(1)),
        Ok("none") => Kind::None,
        _ if bubblewrap_works() => Kind::Bubblewrap,
        _ => landlock_abi().map(Kind::Landlock).unwrap_or(Kind::None),
    })
}

/// Every sandbox that works here, best first, for tests.
pub fn available() -> Vec<Kind> {
    let mut out = Vec::new();
    if bubblewrap_works() {
        out.push(Kind::Bubblewrap);
    }
    out.extend(landlock_abi().map(Kind::Landlock));
    out
}

/// True where a plugin's program must run sandboxed unless the person allows it: Linux. Elsewhere
/// (FreeBSD) it runs as the person, held to its permissions by the app.
pub fn required() -> bool {
    cfg!(target_os = "linux")
}

fn bubblewrap_works() -> bool {
    crate::manifest::which("bwrap").is_some_and(|b| Command::new(b).args(["--unshare-all", "--die-with-parent", "--ro-bind", "/", "/", "true"]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success()))
}

#[cfg(target_os = "linux")]
fn landlock_abi() -> Option<i32> {
    // SAFETY: LANDLOCK_CREATE_RULESET_VERSION with no attributes only asks for the ABI version.
    let v = unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, std::ptr::null::<u8>(), 0usize, 1u32) };
    (v >= 1).then_some(v as i32)
}

#[cfg(not(target_os = "linux"))]
fn landlock_abi() -> Option<i32> {
    None
}

/// The folders of the system a program needs, read-only.
const SYSTEM: &[&str] = &["/usr", "/etc", "/opt", "/bin", "/sbin", "/lib", "/lib32", "/lib64", "/nix/store", "/run/current-system"];

/// The plugin's own temporary folder.
pub fn temp_dir(id: &str) -> PathBuf {
    let base = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_dir()).unwrap_or_else(std::env::temp_dir);
    base.join("rivet-plugins").join(id)
}

/// Stops a program started with [command] or [command_for], and what it started. Under
/// Landlock it leads a process group of its own, which is stopped whole; bubblewrap's ends with
/// bubblewrap. A program with no sandbox has no group of its own, and only it is stopped.
pub fn stop(child: &mut std::process::Child) {
    // Only while it still runs: once it has been waited for, its id can be another program's.
    #[cfg(target_os = "linux")]
    if matches!(child.try_wait(), Ok(None)) {
        // SAFETY: it hasn't been waited for, so its id is still its own, and a group with that
        // id is one it made.
        unsafe {
            libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL);
        }
    }
    let _ = child.kill();
}

/// The environment a sandboxed program gets, before its own.
fn base_env(tmp: &Path) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = ["PATH", "HOME", "LANG", "LANGUAGE", "LC_ALL", "LC_MESSAGES", "LC_CTYPE", "TZ"].iter().filter_map(|k| std::env::var(k).ok().map(|v| (k.to_string(), v))).collect();
    env.push(("TMPDIR".into(), tmp.to_string_lossy().into_owned()));
    env
}

/// What runs in the sandbox: a program with its arguments, the folder it starts in, and whether
/// it reaches the network.
pub struct Run<'a> {
    pub program: &'a Path,
    pub args: &'a [String],
    pub cwd: &'a Path,
    pub network: bool,
}

/// The command that runs a plugin's program, found at `program`, in its folder, held by `kind`,
/// with `env` added; `grants` are the paths its calls named.
pub fn command(kind: Kind, m: &Manifest, program: &Path, env: &[(String, String)], grants: &[Grant]) -> std::io::Result<Command> {
    command_for(kind, m, &Run { program, args: m.program.get(1..).unwrap_or_default(), cwd: &m.dir, network: m.can(Permission::Network) }, env, grants)
}

/// The command that runs `run` for a plugin (its program, or a formatter's filter), held by
/// `kind`, with `env` added; `grants` are the paths it may reach besides the plugin's folder.
pub fn command_for(kind: Kind, m: &Manifest, run: &Run, env: &[(String, String)], grants: &[Grant]) -> std::io::Result<Command> {
    let (id, dir) = (m.id.as_str(), m.dir.as_path());
    if kind == Kind::None {
        let mut c = Command::new(run.program);
        c.args(run.args).current_dir(run.cwd).envs(env.iter().cloned());
        return Ok(c);
    }
    let tmp = temp_dir(id);
    make_private(&tmp)?;
    let env: Vec<(String, String)> = base_env(&tmp).into_iter().chain(env.iter().cloned()).collect();
    let mut c = match kind {
        Kind::Bubblewrap => bubblewrap(run, dir, &tmp, grants)?,
        _ => landlock(kind, run, dir, &tmp, grants),
    };
    c.env_clear().envs(env).current_dir(run.cwd);
    Ok(c)
}

/// Makes a plugin's temporary folder, for this person only. Where there's no runtime folder it's
/// under the shared `/tmp`, so the folders must be this person's own and no link: someone else's
/// `rivet-plugins` there is refused rather than written into.
fn make_private(tmp: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
    let mut b = std::fs::DirBuilder::new();
    b.recursive(true).mode(0o700);
    b.create(tmp)?;
    for d in [tmp.parent(), Some(tmp)].into_iter().flatten() {
        let meta = std::fs::symlink_metadata(d)?;
        #[cfg(target_os = "linux")]
        // SAFETY: geteuid has no arguments and can't fail.
        let mine = meta.uid() == unsafe { libc::geteuid() };
        #[cfg(not(target_os = "linux"))]
        let mine = meta.uid() == std::fs::metadata(rivet_xdg::places::home()).map(|h| h.uid()).unwrap_or(meta.uid());
        if !meta.is_dir() || !mine {
            return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, format!("{} isn't a folder of your own", d.display())));
        }
        if meta.permissions().mode() & 0o077 != 0 {
            std::fs::set_permissions(d, std::fs::Permissions::from_mode(0o700))?;
        }
    }
    Ok(())
}

fn bubblewrap(run: &Run, dir: &Path, tmp: &Path, grants: &[Grant]) -> std::io::Result<Command> {
    let network = run.network;
    let mut c = Command::new(crate::manifest::which("bwrap").unwrap_or_else(|| "bwrap".into()));
    c.args(["--die-with-parent", "--new-session", "--unshare-all"]);
    if network {
        c.arg("--share-net");
    }
    // The sockets of the person's session (the abstract ones are still there with the network
    // shared: X11's, an older session bus) and every socket without `network` are held here.
    #[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        use std::os::fd::AsRawFd;
        use std::os::unix::process::CommandExt;
        let fd = seccomp::file(network)?;
        c.arg("--seccomp").arg(fd.as_raw_fd().to_string());
        // SAFETY: the closure runs in the child between fork and exec and makes one system
        // call, on a descriptor it owns: bwrap is handed the filter's file.
        unsafe {
            c.pre_exec(move || if libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, 0) == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) });
        }
    }
    let mut a = |xs: &[&str]| {
        c.args(xs);
    };
    for s in SYSTEM {
        match std::fs::read_link(s) {
            Ok(target) => a(&["--symlink", &target.to_string_lossy(), s]),
            _ => a(&["--ro-bind-try", s, s]),
        }
    }
    if network {
        a(&["--ro-bind-try", "/run/systemd/resolve", "/run/systemd/resolve"]);
    }
    a(&["--proc", "/proc", "--dev", "/dev", "--ro-bind-try", "/sys", "/sys", "--tmpfs", "/tmp"]);
    let home = rivet_xdg::places::home();
    let p = |x: &Path| x.to_string_lossy().into_owned();
    a(&["--tmpfs", &p(&home), "--dir", &p(tmp), "--bind", &p(tmp), &p(tmp), "--ro-bind", &p(dir), &p(dir)]);
    for g in grants {
        a(&[if g.write { "--bind-try" } else { "--ro-bind-try" }, &p(&g.path), &p(&g.path)]);
    }
    a(&["--chdir", &p(run.cwd), "--", &p(run.program)]);
    c.args(run.args);
    Ok(c)
}

#[cfg(target_os = "linux")]
fn landlock(kind: Kind, run: &Run, dir: &Path, tmp: &Path, grants: &[Grant]) -> Command {
    use std::os::unix::process::CommandExt;
    let Kind::Landlock(abi) = kind else { unreachable!() };
    let network = run.network;
    let rules = landlock::rules(dir, tmp, network, grants);
    let mut c = Command::new(run.program);
    c.args(run.args);
    // SAFETY: the closure runs in the child between fork and exec; it only makes system calls
    // on what was made ready before the fork, and allocates nothing.
    unsafe {
        c.pre_exec(move || landlock::restrict(abi, network, &rules));
    }
    c
}

#[cfg(not(target_os = "linux"))]
fn landlock(_: Kind, run: &Run, _: &Path, _: &Path, _: &[Grant]) -> Command {
    let mut c = Command::new(run.program);
    c.args(run.args);
    c
}

#[cfg(target_os = "linux")]
mod landlock {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    use super::{Grant, SYSTEM};

    const EXECUTE: u64 = 1;
    const WRITE_FILE: u64 = 1 << 1;
    const READ_FILE: u64 = 1 << 2;
    const READ_DIR: u64 = 1 << 3;
    const TRUNCATE: u64 = 1 << 14;
    const IOCTL_DEV: u64 = 1 << 15;
    /// The rights that apply to a file rather than a folder.
    const FILE: u64 = EXECUTE | WRITE_FILE | READ_FILE | TRUNCATE | IOCTL_DEV;
    const READ: u64 = EXECUTE | READ_FILE | READ_DIR;
    const ALL: u64 = u64::MAX;
    const BIND_TCP: u64 = 1;
    const CONNECT_TCP: u64 = 1 << 1;

    /// What each Landlock ABI knows, from the kernel's documentation.
    fn handled(abi: i32) -> u64 {
        match abi {
            1 => (1 << 13) - 1,
            2 => (1 << 14) - 1,
            3 | 4 => (1 << 15) - 1,
            _ => (1 << 16) - 1,
        }
    }

    pub struct Rule {
        path: CString,
        access: u64,
    }

    pub fn rules(dir: &Path, tmp: &Path, network: bool, grants: &[Grant]) -> Vec<Rule> {
        let rule = |p: &Path, access| CString::new(p.as_os_str().as_bytes()).ok().map(|path| Rule { path, access });
        let mut out: Vec<Rule> = SYSTEM.iter().chain(["/proc", "/sys"].iter()).filter_map(|s| rule(Path::new(s), READ)).collect();
        // /dev by its names only, and the few devices every program needs, as bubblewrap's own
        // /dev has them. The rest are the person's: what's typed into their terminals, other
        // programs' shared memory, the camera and the microphone.
        out.extend(rule(Path::new("/dev"), READ_DIR));
        out.extend(["/dev/null", "/dev/zero", "/dev/urandom", "/dev/random", "/dev/full"].iter().filter_map(|s| rule(Path::new(s), READ_FILE | WRITE_FILE)));
        if network {
            out.extend(rule(Path::new("/run/systemd/resolve"), READ));
        }
        out.extend(rule(dir, READ));
        out.extend(rule(tmp, ALL));
        out.extend(grants.iter().filter_map(|g| rule(&g.path, if g.write { ALL } else { READ })));
        out
    }

    #[repr(C)]
    struct RulesetAttr {
        fs: u64,
        net: u64,
        scoped: u64,
    }

    /// From ABI 6: no connecting to an abstract socket, and no signal, outside the sandbox.
    const SCOPE_ABSTRACT_UNIX_SOCKET: u64 = 1;
    const SCOPE_SIGNAL: u64 = 1 << 1;

    #[repr(C, packed)]
    struct PathBeneath {
        allowed: u64,
        parent: i32,
    }

    /// Runs in the child before exec: no allocation, system calls only.
    pub fn restrict(abi: i32, network: bool, rules: &[Rule]) -> std::io::Result<()> {
        let fs = handled(abi);
        let net = if abi >= 4 && !network { BIND_TCP | CONNECT_TCP } else { 0 };
        let scoped = if abi >= 6 { SCOPE_ABSTRACT_UNIX_SOCKET | SCOPE_SIGNAL } else { 0 };
        let attr = RulesetAttr { fs, net, scoped };
        let size = std::mem::size_of::<u64>()
            * if abi >= 6 {
                3
            } else if abi >= 4 {
                2
            } else {
                1
            };
        // SAFETY: plain Landlock system calls on memory owned here and file descriptors opened
        // here, each closed before returning.
        unsafe {
            // A session of its own and an end with the app's, as bubblewrap's --new-session and
            // --die-with-parent give it: no terminal of the app's to read or type into, and one
            // process group to stop.
            libc::setsid();
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL as libc::c_ulong, 0, 0, 0);
            if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            let ruleset = libc::syscall(libc::SYS_landlock_create_ruleset, &attr as *const RulesetAttr, size, 0u32) as i32;
            if ruleset < 0 {
                return Err(std::io::Error::last_os_error());
            }
            for r in rules {
                let fd = libc::open(r.path.as_ptr(), libc::O_PATH | libc::O_CLOEXEC);
                if fd < 0 {
                    continue;
                }
                let mut st: libc::stat = std::mem::zeroed();
                let dir = libc::fstat(fd, &mut st) == 0 && (st.st_mode & libc::S_IFMT) == libc::S_IFDIR;
                let allowed = r.access & fs & if dir { u64::MAX } else { FILE };
                let pb = PathBeneath { allowed, parent: fd };
                if allowed != 0 {
                    libc::syscall(libc::SYS_landlock_add_rule, ruleset, 1u32, &pb as *const PathBeneath, 0u32);
                }
                libc::close(fd);
            }
            let r = libc::syscall(libc::SYS_landlock_restrict_self, ruleset, 0u32);
            libc::close(ruleset);
            if r != 0 {
                return Err(std::io::Error::last_os_error());
            }
        }
        // Landlock doesn't hold a socket's path (the session bus, the compositor's own), nor
        // anything but TCP: the system call filter does.
        #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
        super::seccomp::install(network)?;
        Ok(())
    }
}

/// The system call filter both sandboxes add: no Unix socket (the session bus, Wayland, X11 and
/// the compositor's own would each be a way out), no socket at all without `network`, no
/// io_uring, which makes sockets without the call, and none of the kernel's keyrings, which
/// come with the app's session whatever the sandbox hides (a Kerberos ticket is kept in one).
/// No pair of datagram sockets either: one of those can be sent from to any datagram socket
/// whose path is in reach. Pipes and `socketpair`'s other kinds are untouched.
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod seccomp {
    /// One instruction of a classic BPF program (the kernel's `sock_filter`).
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Ins {
        code: u16,
        jt: u8,
        jf: u8,
        k: u32,
    }

    #[repr(C)]
    struct Program {
        len: u16,
        filter: *const Ins,
    }

    #[cfg(target_arch = "x86_64")]
    const ARCH: u32 = 0xC000_003E;
    #[cfg(target_arch = "aarch64")]
    const ARCH: u32 = 0xC000_00B7;
    const ALLOW: u32 = 0x7fff_0000;
    const ERRNO: u32 = 0x0005_0000;
    const LEN: usize = 18;
    /// The part of a socket's type that says which kind it is (the kernel's SOCK_TYPE_MASK).
    const TYPE: u32 = 0xf;

    /// Reads the architecture and the call's number, then for `socket` its first argument and
    /// for `socketpair` its second.
    pub fn filter(network: bool) -> [Ins; LEN] {
        let ld = |k| Ins { code: 0x20, jt: 0, jf: 0, k };
        let and = |k| Ins { code: 0x54, jt: 0, jf: 0, k };
        let jeq = |k, jt, jf| Ins { code: 0x15, jt, jf, k };
        let jge = |k, jt, jf| Ins { code: 0x35, jt, jf, k };
        let ret = |k| Ins { code: 0x06, jt: 0, jf: 0, k };
        let deny = ret(ERRNO | libc::EACCES as u32);
        [
            ld(4),
            jeq(ARCH, 1, 0),
            deny,
            ld(0),
            // Another ABI's numbers (x32) would slip past the names below.
            jge(0x4000_0000, 12, 0),
            jeq(libc::SYS_io_uring_setup as u32, 11, 0),
            jeq(libc::SYS_keyctl as u32, 10, 0),
            jeq(libc::SYS_add_key as u32, 9, 0),
            jeq(libc::SYS_request_key as u32, 8, 0),
            jeq(libc::SYS_socketpair as u32, 0, 3),
            ld(24),
            and(TYPE),
            jeq(libc::SOCK_DGRAM as u32, 4, 3),
            jeq(libc::SYS_socket as u32, 0, 2),
            ld(16),
            jeq(libc::AF_UNIX as u32, 1, if network { 0 } else { 1 }),
            ret(ALLOW),
            deny,
        ]
    }

    /// Runs in the child before exec, after no_new_privs is set: no allocation.
    pub fn install(network: bool) -> std::io::Result<()> {
        let f = filter(network);
        let prog = Program { len: LEN as u16, filter: f.as_ptr() };
        // SAFETY: the program outlives the call, which copies it.
        if unsafe { libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER as libc::c_ulong, &prog as *const Program) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    /// The filter in a file in memory, as bubblewrap's `--seccomp` reads it.
    pub fn file(network: bool) -> std::io::Result<std::os::fd::OwnedFd> {
        use std::io::{Seek, Write};
        use std::os::fd::FromRawFd;
        let f = filter(network);
        // SAFETY: Ins is plain data with no padding (8 bytes), read as bytes for its own length.
        let bytes = unsafe { std::slice::from_raw_parts(f.as_ptr() as *const u8, std::mem::size_of_val(&f)) };
        // SAFETY: a new descriptor, owned by the File from here.
        let fd = unsafe { libc::memfd_create(c"rivet-plugin-seccomp".as_ptr(), libc::MFD_CLOEXEC) };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut file = unsafe { std::fs::File::from_raw_fd(fd) };
        file.write_all(bytes)?;
        file.rewind()?;
        Ok(file.into())
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    fn says(kind: Kind, network: bool, script: &str) -> String {
        let dir = std::env::temp_dir().join(format!("rivet-ext-sandbox-unit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let m = Manifest::parse("sockets", &dir, "");
        let python = crate::manifest::which("python3").unwrap();
        let args = ["-c".to_string(), script.to_string()];
        let mut c = command_for(kind, &m, &Run { program: &python, args: &args, cwd: &dir, network }, &[], &[]).unwrap();
        let out = c.output().unwrap();
        assert!(out.status.success(), "{kind:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// The session bus, Wayland and the compositor's socket are Unix sockets: a plugin's program
    /// can't make one under either sandbox, with the network or without, and without it can make
    /// no socket at all. Pipes between its own processes still work.
    #[test]
    fn no_way_out_through_a_socket() {
        if crate::manifest::which("python3").is_none() || !cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) {
            eprintln!("no python3: skipped");
            return;
        }
        let try_socket = |family: &str| format!("import socket\ntry:\n    socket.socket(socket.{family}, socket.SOCK_DGRAM).close()\n    print('open')\nexcept OSError:\n    print('held')");
        for kind in available() {
            for network in [false, true] {
                assert_eq!(says(kind, network, &try_socket("AF_UNIX")), "held", "{kind:?}, network {network}");
            }
            assert_eq!(says(kind, false, &try_socket("AF_INET")), "held", "{kind:?}");
            assert_eq!(says(kind, true, &try_socket("AF_INET")), "open", "{kind:?}");
            assert_eq!(says(kind, false, "import socket, subprocess\na, b = socket.socketpair()\na.send(b'x')\nprint(subprocess.run(['echo', b.recv(1).decode()], capture_output=True, text=True).stdout.strip())"), "x", "{kind:?}");
        }
    }

    /// A datagram socket can be sent to by its path from any other, a pair's included, so a pair
    /// of them isn't made either: a socket in a folder the plugin was given stays out of reach.
    #[test]
    fn no_datagram_pair_to_send_from() {
        if crate::manifest::which("python3").is_none() || !cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) {
            eprintln!("no python3: skipped");
            return;
        }
        let dir = std::env::temp_dir().join(format!("rivet-ext-sandbox-unit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("listening");
        for kind in available() {
            let _ = std::fs::remove_file(&path);
            let listening = std::os::unix::net::UnixDatagram::bind(&path).unwrap();
            listening.set_nonblocking(true).unwrap();
            let send = format!("import socket\ntry:\n    a, b = socket.socketpair(socket.AF_UNIX, socket.SOCK_DGRAM)\n    a.sendto(b'out', '{}')\n    print('open')\nexcept OSError:\n    print('held')", path.display());
            for network in [false, true] {
                assert_eq!(says(kind, network, &send), "held", "{kind:?}, network {network}");
            }
            assert!(listening.recv(&mut [0; 8]).is_err(), "{kind:?}: nothing arrived");
        }
        let _ = std::fs::remove_file(&path);
    }

    /// What comes with the app's session, whatever the sandbox hides of its files: the
    /// kernel's keyrings, the terminals the person types into, and the session itself.
    #[test]
    fn no_keyring_and_no_terminal_of_the_persons() {
        if crate::manifest::which("python3").is_none() || !cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) {
            eprintln!("no python3: skipped");
            return;
        }
        // A terminal of the test's own, standing in for one the person has open.
        let mut name: [libc::c_char; 128] = [0; 128];
        // SAFETY: plain calls on a descriptor opened here and a buffer of the length given.
        let master = unsafe { libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY) };
        let made = master >= 0 && unsafe { libc::grantpt(master) == 0 && libc::unlockpt(master) == 0 && libc::ptsname_r(master, name.as_mut_ptr(), name.len()) == 0 };
        assert!(made, "no terminal to try");
        // SAFETY: ptsname_r wrote a string that ends inside the buffer.
        let terminal = unsafe { std::ffi::CStr::from_ptr(name.as_ptr()) }.to_string_lossy().into_owned();
        // Held by the filter (EACCES), or by whatever holds the tests themselves (EPERM, ENOSYS).
        let keyring = format!("import ctypes\nlibc = ctypes.CDLL(None, use_errno=True)\nprint('held' if libc.syscall({}, 0, -3, 0) < 0 and ctypes.get_errno() in (13, 1, 38) else 'open')", libc::SYS_keyctl);
        let read_terminal = format!("import os\ntry:\n    os.close(os.open('{terminal}', os.O_RDONLY | os.O_NOCTTY | os.O_NONBLOCK))\n    print('open')\nexcept OSError:\n    print('held')");
        let session = "import os\nprint('own' if os.getsid(0) == os.getpid() else 'shared')";
        for kind in available() {
            for network in [false, true] {
                assert_eq!(says(kind, network, &keyring), "held", "{kind:?}, network {network}");
            }
            assert_eq!(says(kind, false, &read_terminal), "held", "{kind:?}");
            // bubblewrap's is a new session too, led by the process it keeps above the program.
            if matches!(kind, Kind::Landlock(_)) {
                assert_eq!(says(kind, false, session), "own", "{kind:?}");
            }
            assert_eq!(says(kind, false, "print(open('/dev/urandom', 'rb').read(4) != b'' and open('/dev/null', 'w').write('x'))"), "1", "{kind:?}");
        }
        // SAFETY: opened above.
        unsafe { libc::close(master) };
    }

    #[test]
    fn the_temporary_folder_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let t = std::env::temp_dir().join(format!("rivet-ext-private-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(&t).unwrap();
        make_private(&t.join("rivet-plugins/mine")).unwrap();
        assert_eq!(std::fs::metadata(t.join("rivet-plugins")).unwrap().permissions().mode() & 0o777, 0o700);
        // A link where the folder should be (someone else's, in a shared /tmp) is refused.
        std::fs::create_dir_all(t.join("elsewhere")).unwrap();
        std::fs::create_dir_all(t.join("shared")).unwrap();
        std::os::unix::fs::symlink(t.join("elsewhere"), t.join("shared/rivet-plugins")).unwrap();
        assert!(make_private(&t.join("shared/rivet-plugins/mine")).is_err());
        let _ = std::fs::remove_dir_all(&t);
    }
}
