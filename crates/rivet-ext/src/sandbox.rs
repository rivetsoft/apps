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

/// The environment a sandboxed program gets, before its own.
fn base_env(tmp: &Path) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = ["PATH", "HOME", "LANG", "LANGUAGE", "LC_ALL", "LC_MESSAGES", "LC_CTYPE", "TZ"].iter().filter_map(|k| std::env::var(k).ok().map(|v| (k.to_string(), v))).collect();
    env.push(("TMPDIR".into(), tmp.to_string_lossy().into_owned()));
    env
}

/// The command that runs a plugin's program, found at `program`, in its folder, held by `kind`,
/// with `env` added; `grants` are the paths its calls named.
pub fn command(kind: Kind, m: &Manifest, program: &Path, env: &[(String, String)], grants: &[Grant]) -> std::io::Result<Command> {
    let (id, args, dir, network) = (m.id.as_str(), m.program.get(1..).unwrap_or_default(), m.dir.as_path(), m.can(Permission::Network));
    if kind == Kind::None {
        let mut c = Command::new(program);
        c.args(args).current_dir(dir).envs(env.iter().cloned());
        return Ok(c);
    }
    let tmp = temp_dir(id);
    std::fs::create_dir_all(&tmp)?;
    let env: Vec<(String, String)> = base_env(&tmp).into_iter().chain(env.iter().cloned()).collect();
    let mut c = match kind {
        Kind::Bubblewrap => bubblewrap(program, args, dir, &tmp, network, grants),
        _ => landlock(kind, program, args, dir, &tmp, network, grants),
    };
    c.env_clear().envs(env).current_dir(dir);
    Ok(c)
}

fn bubblewrap(program: &Path, args: &[String], dir: &Path, tmp: &Path, network: bool, grants: &[Grant]) -> Command {
    let mut c = Command::new(crate::manifest::which("bwrap").unwrap_or_else(|| "bwrap".into()));
    c.args(["--die-with-parent", "--new-session", "--unshare-all"]);
    if network {
        c.arg("--share-net");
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
    a(&["--chdir", &p(dir), "--", &p(program)]);
    c.args(args);
    c
}

#[cfg(target_os = "linux")]
fn landlock(kind: Kind, program: &Path, args: &[String], dir: &Path, tmp: &Path, network: bool, grants: &[Grant]) -> Command {
    use std::os::unix::process::CommandExt;
    let Kind::Landlock(abi) = kind else { unreachable!() };
    let rules = landlock::rules(dir, tmp, network, grants);
    let mut c = Command::new(program);
    c.args(args);
    // SAFETY: the closure runs in the child between fork and exec; it only makes system calls
    // on what was made ready before the fork, and allocates nothing.
    unsafe {
        c.pre_exec(move || landlock::restrict(abi, network, &rules));
    }
    c
}

#[cfg(not(target_os = "linux"))]
fn landlock(_: Kind, program: &Path, args: &[String], _: &Path, _: &Path, _: bool, _: &[Grant]) -> Command {
    let mut c = Command::new(program);
    c.args(args);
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
        let mut out: Vec<Rule> = SYSTEM.iter().chain(["/proc", "/sys", "/dev"].iter()).filter_map(|s| rule(Path::new(s), READ)).collect();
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
    }

    #[repr(C, packed)]
    struct PathBeneath {
        allowed: u64,
        parent: i32,
    }

    /// Runs in the child before exec: no allocation, system calls only.
    pub fn restrict(abi: i32, network: bool, rules: &[Rule]) -> std::io::Result<()> {
        let fs = handled(abi);
        let net = if abi >= 4 && !network { BIND_TCP | CONNECT_TCP } else { 0 };
        let attr = RulesetAttr { fs, net };
        let size = if abi >= 4 { std::mem::size_of::<RulesetAttr>() } else { std::mem::size_of::<u64>() };
        // SAFETY: plain Landlock system calls on memory owned here and file descriptors opened
        // here, each closed before returning.
        unsafe {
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
        Ok(())
    }
}
