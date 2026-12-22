//! Keeping a Rivet's engine away from what it mustn't read on disk. Claude runs with no tools of
//! its own, but Codex's read-only sandbox lets it run reads such as cat anywhere the process can,
//! and Grok's own file tools may read without asking. So the process itself, and everything it
//! starts, is confined with Landlock before it runs: the caller names folders to hide (another
//! vault, the server's instances) and folders it may still reach inside them (its own work folder,
//! its home, its sign-in, the memories).
//!
//! Landlock only allows, so hiding is done by carving: every folder from the root down to a hidden
//! one is left without a rule, and each of their other entries gets full access. What's hidden,
//! and those folders' own listings, are then out of reach; everything else is as it was. Symbolic
//! links among those entries get no rule of their own, so a link into a hidden folder leads
//! nowhere. Landlock also keeps the process from tracing or reading the memory and environment of
//! any process outside it, such as the app or server that started it.
//!
//! Needs Linux 5.13 or later with Landlock on. Where it isn't there, [Confine::required] decides:
//! the engine doesn't start (on a server, where other people's data is on the disk), or starts as
//! before (on a person's own computer).

#[cfg(target_os = "linux")]
use std::os::fd::FromRawFd;
use std::os::fd::{AsRawFd, OwnedFd};
use std::path::{Path, PathBuf};

/// What an engine's process may reach on disk. See the module notes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Confine {
    /// Folders and files the process can't open, list or change, nor anything inside them.
    pub hide: Vec<PathBuf>,
    /// Folders it may still change, even inside a hidden one, made when missing. The engine's work
    /// folder, home and sign-in are added to these on their own.
    pub open: Vec<PathBuf>,
    /// Folders and files it may still read, even inside a hidden one.
    pub read: Vec<PathBuf>,
    /// Refuse to start the engine when the system can't confine it.
    pub required: bool,
}

/// Said when the engine can't be confined and must be.
pub const UNAVAILABLE: &str = "This server can't keep a Rivet's provider away from the rest of its data, so the provider didn't start. The server needs Linux 5.13 or later with Landlock turned on, and in a container a seccomp profile that allows Landlock.";

#[cfg(target_os = "linux")]
mod sys {
    pub const CREATE_RULESET_VERSION: u32 = 1;
    pub const RULE_PATH_BENEATH: u32 = 1;
    pub const EXECUTE: u64 = 1 << 0;
    pub const WRITE_FILE: u64 = 1 << 1;
    pub const READ_FILE: u64 = 1 << 2;
    pub const READ_DIR: u64 = 1 << 3;
    pub const TRUNCATE: u64 = 1 << 14;
    pub const IOCTL_DEV: u64 = 1 << 15;
    pub const RESOLVE_UNIX: u64 = 1 << 16;

    #[repr(C)]
    pub struct RulesetAttr {
        pub handled_access_fs: u64,
    }

    #[repr(C, packed)]
    pub struct PathBeneathAttr {
        pub allowed_access: u64,
        pub parent_fd: i32,
    }

    /// The rights this kernel's Landlock knows, all of them handled, so none is left open by
    /// default: ABI 1 has 13, 2 adds moving files between folders, 3 truncating, 5 device ioctls,
    /// and 9 connecting to a socket by its path, so one in a hidden folder can't be reached.
    pub fn rights(abi: i64) -> u64 {
        let mut all = (1 << 13) - 1;
        if abi >= 2 {
            all |= 1 << 13;
        }
        if abi >= 3 {
            all |= TRUNCATE;
        }
        if abi >= 5 {
            all |= IOCTL_DEV;
        }
        if abi >= 9 {
            all |= RESOLVE_UNIX;
        }
        all
    }

    /// The rights that apply to a file rather than a folder.
    pub fn file_rights(all: u64) -> u64 {
        all & (EXECUTE | WRITE_FILE | READ_FILE | TRUNCATE | IOCTL_DEV | RESOLVE_UNIX)
    }
}

/// A ruleset made in this process, to be put on the child between fork and exec. Only Linux
/// makes one.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) struct Ruleset(OwnedFd);

impl Ruleset {
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(crate) fn fd(&self) -> i32 {
        self.0.as_raw_fd()
    }
}

/// The Landlock ABI this system has, or None when it has none (an old kernel, Landlock off, or a
/// container whose seccomp profile blocks it).
#[cfg(target_os = "linux")]
pub fn available() -> Option<i64> {
    // SAFETY: asks for the version only; no pointer is read.
    let abi = unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, std::ptr::null::<sys::RulesetAttr>(), 0usize, sys::CREATE_RULESET_VERSION) };
    (abi >= 1).then_some(abi)
}

#[cfg(not(target_os = "linux"))]
pub fn available() -> Option<i64> {
    None
}

/// Whether a confined process is also kept from sockets in hidden folders: Landlock's ninth
/// version on. Before it, a hidden folder's files can't be read, but a socket in it still answers.
pub fn hides_sockets() -> bool {
    available().is_some_and(|abi| abi >= 9)
}

impl Confine {
    /// The ruleset for a process, with its own folders (work folder, home, sign-in) open too. None
    /// when there's nothing to hide, or when the system can't confine and it isn't required.
    #[cfg(target_os = "linux")]
    pub(crate) fn ruleset(&self, own: &[&Path]) -> crate::Result<Option<Ruleset>> {
        self.ruleset_with(available(), own)
    }

    /// [Confine::ruleset] with the system's Landlock ABI given, so a test can take it away.
    #[cfg(target_os = "linux")]
    fn ruleset_with(&self, abi: Option<i64>, own: &[&Path]) -> crate::Result<Option<Ruleset>> {
        if self.hide.is_empty() {
            return Ok(None);
        }
        let Some(abi) = abi else {
            return if self.required { Err(crate::Error::Failed(UNAVAILABLE.into())) } else { Ok(None) };
        };
        let all = sys::rights(abi);
        let attr = sys::RulesetAttr { handled_access_fs: all };
        // SAFETY: attr outlives the call and its size is passed with it.
        let fd = unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, &attr as *const sys::RulesetAttr, std::mem::size_of::<sys::RulesetAttr>(), 0u32) };
        if fd < 0 {
            return if self.required { Err(crate::Error::Failed(UNAVAILABLE.into())) } else { Ok(None) };
        }
        // SAFETY: the kernel just gave this descriptor, and nothing else owns it.
        let set = Ruleset(unsafe { OwnedFd::from_raw_fd(fd as i32) });
        let failed = |what: &Path| crate::Error::Failed(format!("The provider didn't start: {} couldn't be set apart for it.", what.display()));
        let hidden: Vec<PathBuf> = self.hide.iter().filter_map(|p| std::fs::canonicalize(p).ok()).collect();
        // An entry beside the way down can go between listing and opening it (other programs'
        // files in /tmp), and a rule missed there only takes access away, so it isn't an error.
        for path in carve(&hidden) {
            let _ = allow(&set, &path, all);
        }
        for dir in self.open.iter().map(PathBuf::as_path).chain(own.iter().copied()) {
            let _ = std::fs::create_dir_all(dir);
            allow(&set, dir, all).map_err(|_| failed(dir))?;
        }
        for path in &self.read {
            if path.exists() {
                // A socket among these is one the process is meant to ask over.
                allow(&set, path, all & (sys::READ_FILE | sys::READ_DIR | sys::EXECUTE | sys::RESOLVE_UNIX)).map_err(|_| failed(path))?;
            }
        }
        Ok(Some(set))
    }

    #[cfg(not(target_os = "linux"))]
    pub(crate) fn ruleset(&self, _own: &[&Path]) -> crate::Result<Option<Ruleset>> {
        if self.required && !self.hide.is_empty() { Err(crate::Error::Failed(UNAVAILABLE.into())) } else { Ok(None) }
    }
}

/// Every path to give full access to so that all but the hidden ones stays reachable: the other
/// entries of each folder on the way down to a hidden one. Symbolic links are left out.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn carve(hidden: &[PathBuf]) -> Vec<PathBuf> {
    let mut on_the_way: Vec<&Path> = hidden.iter().flat_map(|h| h.ancestors().skip(1)).collect();
    on_the_way.sort();
    on_the_way.dedup();
    let mut out = Vec::new();
    for dir in &on_the_way {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = e.path();
            if hidden.contains(&path) || on_the_way.contains(&path.as_path()) || e.file_type().is_ok_and(|t| t.is_symlink()) {
                continue;
            }
            out.push(path);
        }
    }
    out
}

/// Adds one path's rights to the ruleset; a file gets only the rights a file can have.
#[cfg(target_os = "linux")]
fn allow(set: &Ruleset, path: &Path, rights: u64) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(std::io::Error::other)?;
    // SAFETY: c is a valid path string.
    let raw = unsafe { libc::open(c.as_ptr(), libc::O_PATH | libc::O_CLOEXEC) };
    if raw < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: open just gave this descriptor.
    let fd = unsafe { OwnedFd::from_raw_fd(raw) };
    let is_dir = std::fs::metadata(path).is_ok_and(|m| m.is_dir());
    let attr = sys::PathBeneathAttr { allowed_access: if is_dir { rights } else { sys::file_rights(rights) }, parent_fd: fd.as_raw_fd() };
    // SAFETY: attr and both descriptors outlive the call.
    let r = unsafe { libc::syscall(libc::SYS_landlock_add_rule, set.fd(), sys::RULE_PATH_BENEATH, &attr as *const sys::PathBeneathAttr, 0u32) };
    if r < 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
}

/// Puts the ruleset on the calling process. Runs in the child between fork and exec, so it makes
/// only system calls.
#[cfg(target_os = "linux")]
pub(crate) fn restrict(fd: i32) -> std::io::Result<()> {
    // SAFETY: plain system calls with no pointers.
    unsafe {
        if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0 {
            return Err(std::io::Error::last_os_error());
        }
        if libc::syscall(libc::SYS_landlock_restrict_self, fd, 0u32) != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carving_leaves_out_the_hidden_folder_the_way_to_it_and_links() {
        let root = std::env::temp_dir().join(format!("rivet-engine-carve-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["notes/Diary", "notes/Work", "home"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::os::unix::fs::symlink(root.join("notes/Diary"), root.join("home/diary")).unwrap();
        let carved = carve(&[root.join("notes/Diary")]);
        assert!(carved.contains(&root.join("notes/Work")) && carved.contains(&root.join("home")));
        assert!(!carved.contains(&root.join("notes/Diary")) && !carved.contains(&root.join("notes")) && !carved.contains(&root));
        assert!(!carved.iter().any(|p| p.starts_with(root.join("home/diary"))), "a link is never given a rule");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn entries_coming_and_going_beside_a_hidden_folder_dont_stop_the_engine() {
        if available().is_none() {
            return;
        }
        let root = std::env::temp_dir().join(format!("rivet-engine-churn-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("hidden")).unwrap();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let churn = {
            let (root, stop) = (root.clone(), stop.clone());
            std::thread::spawn(move || {
                let mut n = 0u64;
                while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                    let d = root.join(format!("other-{}", n % 64));
                    let _ = if (n / 64).is_multiple_of(2) { std::fs::create_dir(&d) } else { std::fs::remove_dir(&d) };
                    n += 1;
                }
            })
        };
        let confine = Confine { hide: vec![root.join("hidden")], required: true, ..Confine::default() };
        let built = (0..200).map(|_| confine.ruleset(&[]).map(|r| r.is_some())).collect::<Vec<_>>();
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        churn.join().unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert!(built.iter().all(|b| matches!(b, Ok(true))), "{:?}", built.iter().find(|b| b.is_err()));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_socket_in_a_hidden_folder_cant_be_reached_and_one_its_given_can() {
        use std::os::unix::process::CommandExt;
        if !hides_sockets() {
            return;
        }
        let root = std::env::temp_dir().join(format!("rivet-engine-sockets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("hidden")).unwrap();
        let (kept, given) = (root.join("hidden/kept.sock"), root.join("hidden/given.sock"));
        let _listeners = [std::os::unix::net::UnixListener::bind(&kept).unwrap(), std::os::unix::net::UnixListener::bind(&given).unwrap()];
        let confine = Confine { hide: vec![root.join("hidden")], read: vec![given.clone()], required: true, ..Confine::default() };
        let rules = confine.ruleset(&[]).unwrap().unwrap();
        let reach = |socket: &Path| {
            let fd = rules.fd();
            let mut c = std::process::Command::new("python3");
            c.args(["-c", "import socket, sys\ns = socket.socket(socket.AF_UNIX)\ns.connect(sys.argv[1])", &socket.to_string_lossy()]).stderr(std::process::Stdio::null());
            // SAFETY: restrict makes only system calls.
            unsafe { c.pre_exec(move || restrict(fd)) };
            c.status().unwrap().success()
        };
        assert!(!reach(&kept), "a socket in a hidden folder doesn't answer");
        assert!(reach(&given), "one named among what it may read does");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn without_landlock_a_server_refuses_and_a_desktop_starts_as_before() {
        let hide = vec![std::env::temp_dir()];
        let server = Confine { hide: hide.clone(), required: true, ..Confine::default() };
        let desktop = Confine { hide, required: false, ..Confine::default() };
        assert!(matches!(server.ruleset_with(None, &[]), Err(crate::Error::Failed(why)) if why == UNAVAILABLE));
        assert!(matches!(desktop.ruleset_with(None, &[]), Ok(None)));
        assert!(matches!(Confine { required: true, ..Confine::default() }.ruleset_with(None, &[]), Ok(None)), "nothing to hide needs nothing");
    }
}
