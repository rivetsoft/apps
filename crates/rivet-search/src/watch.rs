//! Hearing of changes: inotify on Linux, a watch on each indexed folder. Elsewhere (FreeBSD,
//! where kqueue would hold every folder open) there is nothing to hear and the indexer walks
//! the folders again every ten minutes. Either way the indexing thread sleeps in `poll` here,
//! and wakes for a change, a word from the program (`Wake`) or the time given.

use std::collections::{BTreeSet, HashMap};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// What happened while waiting.
#[derive(Debug, Default)]
pub struct Heard {
    /// Folders in which something was made, changed, moved or removed.
    pub dirs: BTreeSet<PathBuf>,
    /// An ignore file changed, or changes were lost: everything is to be looked over again.
    pub all: bool,
    /// The program asked for attention.
    pub woken: bool,
}

/// The other end of the watcher's sleep: `wake` ends it.
#[derive(Clone)]
pub struct Wake(std::sync::Arc<OwnedFd>);

impl Wake {
    pub fn wake(&self) {
        // SAFETY: the descriptor is open as long as this holds it.
        unsafe { libc::write(self.0.as_raw_fd(), [1u8].as_ptr().cast(), 1) };
    }
}

pub struct Watcher {
    pipe: OwnedFd,
    #[cfg(target_os = "linux")]
    ino: Option<OwnedFd>,
    #[cfg(target_os = "linux")]
    dirs: HashMap<i32, PathBuf>,
    by_path: HashMap<PathBuf, i32>,
    /// The system's limit on watches was reached: some folders aren't heard.
    pub short: bool,
}

impl Watcher {
    pub fn new() -> std::io::Result<(Watcher, Wake)> {
        let mut fds = [0i32; 2];
        // SAFETY: `fds` is the two descriptors pipe fills in.
        if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: both were just opened and belong to nothing else.
        let (read, write) = unsafe { (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1])) };
        for fd in [&read, &write] {
            // SAFETY: plain flag changes on descriptors this owns.
            unsafe {
                libc::fcntl(fd.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK);
                libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC);
            }
        }
        #[cfg(target_os = "linux")]
        let ino = {
            // SAFETY: no arguments but flags.
            let fd = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
            // SAFETY: just opened.
            (fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd) })
        };
        Ok((
            Watcher {
                pipe: read,
                #[cfg(target_os = "linux")]
                ino,
                #[cfg(target_os = "linux")]
                dirs: HashMap::new(),
                by_path: HashMap::new(),
                short: false,
            },
            Wake(std::sync::Arc::new(write)),
        ))
    }

    /// Whether changes are heard as they happen (else the folders are walked now and then).
    pub fn live(&self) -> bool {
        #[cfg(target_os = "linux")]
        {
            self.ino.is_some() && !self.short
        }
        #[cfg(not(target_os = "linux"))]
        {
            false
        }
    }

    /// Whether `dir` is one the indexer knows (watched, where that's possible).
    pub fn has(&self, dir: &Path) -> bool {
        self.by_path.contains_key(dir)
    }

    /// The known folders directly inside `dir`.
    pub fn children(&self, dir: &Path) -> Vec<PathBuf> {
        self.by_path.keys().filter(|p| p.parent() == Some(dir)).cloned().collect()
    }

    pub fn add(&mut self, dir: &Path) {
        if self.by_path.contains_key(dir) {
            return;
        }
        #[allow(unused_mut)]
        let mut wd = -1 - self.by_path.len() as i32;
        #[cfg(target_os = "linux")]
        if let Some(ino) = &self.ino
            && let Ok(c) = std::ffi::CString::new(std::os::unix::ffi::OsStrExt::as_bytes(dir.as_os_str()))
        {
            let mask = libc::IN_CLOSE_WRITE | libc::IN_CREATE | libc::IN_DELETE | libc::IN_MOVED_FROM | libc::IN_MOVED_TO | libc::IN_DELETE_SELF | libc::IN_MOVE_SELF | libc::IN_ONLYDIR | libc::IN_EXCL_UNLINK;
            // SAFETY: a path that ends in a zero byte, and a descriptor this owns.
            let got = unsafe { libc::inotify_add_watch(ino.as_raw_fd(), c.as_ptr(), mask) };
            if got >= 0 {
                wd = got;
                self.dirs.insert(wd, dir.to_path_buf());
            } else if std::io::Error::last_os_error().raw_os_error() == Some(libc::ENOSPC) {
                self.short = true;
            }
        }
        self.by_path.insert(dir.to_path_buf(), wd);
    }

    /// Forget `dir` and every folder under it.
    pub fn drop_under(&mut self, dir: &Path) {
        let gone: Vec<PathBuf> = self.by_path.keys().filter(|p| p.starts_with(dir)).cloned().collect();
        for p in gone {
            #[allow(unused_variables)]
            if let Some(wd) = self.by_path.remove(&p) {
                #[cfg(target_os = "linux")]
                if let (Some(ino), true) = (&self.ino, wd >= 0) {
                    self.dirs.remove(&wd);
                    // SAFETY: a descriptor this owns; a watch already gone is an error nobody minds.
                    unsafe { libc::inotify_rm_watch(ino.as_raw_fd(), wd) };
                }
            }
        }
    }

    pub fn clear(&mut self) {
        self.drop_under(Path::new("/"));
        self.short = false;
    }

    /// Sleep until something changes, `Wake::wake` is called or `timeout` passes.
    pub fn wait(&mut self, timeout: Duration) -> Heard {
        let mut heard = Heard::default();
        let mut fds = vec![libc::pollfd { fd: self.pipe.as_raw_fd(), events: libc::POLLIN, revents: 0 }];
        #[cfg(target_os = "linux")]
        if let Some(ino) = &self.ino {
            fds.push(libc::pollfd { fd: ino.as_raw_fd(), events: libc::POLLIN, revents: 0 });
        }
        // SAFETY: `fds` is that many pollfds.
        unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, timeout.as_millis().min(i32::MAX as u128) as i32) };
        let mut buf = [0u8; 16 * 1024];
        // SAFETY: reads into a buffer of that length; the pipe doesn't block.
        while unsafe { libc::read(self.pipe.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) } > 0 {
            heard.woken = true;
        }
        #[cfg(target_os = "linux")]
        if let Some(ino) = &self.ino {
            loop {
                // SAFETY: as above.
                let n = unsafe { libc::read(ino.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) };
                if n <= 0 {
                    break;
                }
                let (mut at, n) = (0usize, n as usize);
                const HEAD: usize = std::mem::size_of::<libc::inotify_event>();
                while at + HEAD <= n {
                    // SAFETY: the kernel wrote a whole event here; it's read unaligned.
                    let ev: libc::inotify_event = unsafe { std::ptr::read_unaligned(buf.as_ptr().add(at).cast()) };
                    let name = &buf[at + HEAD..(at + HEAD + ev.len as usize).min(n)];
                    let name = &name[..name.iter().position(|b| *b == 0).unwrap_or(name.len())];
                    at += HEAD + ev.len as usize;
                    if ev.mask & libc::IN_Q_OVERFLOW != 0 {
                        heard.all = true;
                        continue;
                    }
                    let Some(dir) = self.dirs.get(&ev.wd) else { continue };
                    if crate::walk::IGNORE_FILES.iter().any(|f| f.as_bytes() == name) {
                        heard.all = true;
                    }
                    // The folder itself went: the one above it has to look.
                    if ev.mask & (libc::IN_DELETE_SELF | libc::IN_MOVE_SELF) != 0 {
                        heard.dirs.insert(dir.parent().unwrap_or(dir).to_path_buf());
                    } else if ev.mask & libc::IN_IGNORED == 0 {
                        heard.dirs.insert(dir.clone());
                    }
                }
            }
        }
        heard
    }
}
