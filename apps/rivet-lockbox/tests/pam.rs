//! pam_rivet_lockbox.so in a real Linux-PAM stack, run without root: the stack comes from a
//! folder of the test's own (pam_start_confdir), the person is whoever runs the test, and the
//! keyring is Rivet Lockbox on a private bus with a temporary home. A small module compiled
//! here stands in for pam_unix, taking the password from the conversation without checking it.
//! Skipped, saying so, without a C compiler, PAM's headers or pam_start_confdir.

mod common;

use common::{BIN, Bus};
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const PAM_SUCCESS: c_int = 0;
const PAM_PROMPT_ECHO_OFF: c_int = 1;
const PAM_CONV_ERR: c_int = 19;

#[repr(C)]
struct Message {
    style: c_int,
    msg: *const c_char,
}

#[repr(C)]
struct Response {
    resp: *mut c_char,
    retcode: c_int,
}

type ConvFn = extern "C" fn(c_int, *mut *const Message, *mut *mut Response, *mut c_void) -> c_int;

#[repr(C)]
struct Conv {
    conv: ConvFn,
    data: *mut c_void,
}

#[link(name = "pam")]
unsafe extern "C" {
    fn pam_authenticate(pamh: *mut c_void, flags: c_int) -> c_int;
    fn pam_open_session(pamh: *mut c_void, flags: c_int) -> c_int;
    fn pam_close_session(pamh: *mut c_void, flags: c_int) -> c_int;
    fn pam_chauthtok(pamh: *mut c_void, flags: c_int) -> c_int;
    fn pam_putenv(pamh: *mut c_void, name_value: *const c_char) -> c_int;
    fn pam_end(pamh: *mut c_void, status: c_int) -> c_int;
}

type StartConfdir = unsafe extern "C" fn(*const c_char, *const c_char, *const Conv, *const c_char, *mut *mut c_void) -> c_int;

/// The answers the conversation gives, in order, to password prompts.
struct Answers(Vec<CString>);

extern "C" fn converse(n: c_int, msgs: *mut *const Message, out: *mut *mut Response, data: *mut c_void) -> c_int {
    // SAFETY: data is the Answers the test passed to pam_start_confdir, alive for the call.
    let answers = unsafe { &mut *(data as *mut Answers) };
    // SAFETY: an array PAM frees, with each answer strdup'd as PAM expects.
    unsafe {
        let replies = libc::calloc(n as usize, std::mem::size_of::<Response>()) as *mut Response;
        for i in 0..n as usize {
            let m = &**msgs.add(i);
            if m.style == PAM_PROMPT_ECHO_OFF {
                if answers.0.is_empty() {
                    libc::free(replies as *mut c_void);
                    return PAM_CONV_ERR;
                }
                let a = answers.0.remove(0);
                (*replies.add(i)).resp = libc::strdup(a.as_ptr());
            }
        }
        *out = replies;
    }
    PAM_SUCCESS
}

const STAND_IN: &str = r#"
#include <security/pam_modules.h>
#include <security/pam_ext.h>
#include <stddef.h>
int pam_sm_authenticate(pam_handle_t *h, int f, int c, const char **v) { const char *p; return pam_get_authtok(h, PAM_AUTHTOK, &p, NULL); }
int pam_sm_setcred(pam_handle_t *h, int f, int c, const char **v) { return PAM_SUCCESS; }
int pam_sm_acct_mgmt(pam_handle_t *h, int f, int c, const char **v) { return PAM_SUCCESS; }
int pam_sm_open_session(pam_handle_t *h, int f, int c, const char **v) { return PAM_SUCCESS; }
int pam_sm_close_session(pam_handle_t *h, int f, int c, const char **v) { return PAM_SUCCESS; }
int pam_sm_chauthtok(pam_handle_t *h, int f, int c, const char **v) {
    const char *p;
    if (f & PAM_PRELIM_CHECK) return pam_get_authtok(h, PAM_OLDAUTHTOK, &p, NULL);
    return pam_get_authtok_noverify(h, &p, NULL);
}
"#;

struct Pam {
    confdir: PathBuf,
    start: StartConfdir,
    user: CString,
    env: Vec<CString>,
}

impl Pam {
    fn new(bus: &Bus, module: &Path, helper: &str) -> Option<Self> {
        // SAFETY: looking a symbol up by name; a missing one is null.
        let f = unsafe { libc::dlsym(libc::RTLD_DEFAULT, c"pam_start_confdir".as_ptr()) };
        if f.is_null() {
            eprintln!("skipped: this PAM has no pam_start_confdir");
            return None;
        }
        // SAFETY: pam_start_confdir has this signature in Linux-PAM 1.4 and later.
        let start: StartConfdir = unsafe { std::mem::transmute(f) };
        let dir = bus.dir.join("pam");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("stand-in.c"), STAND_IN).unwrap();
        let stand_in = dir.join("stand-in.so");
        let built = std::process::Command::new("cc").args(["-shared", "-fPIC", "-o"]).arg(&stand_in).arg(dir.join("stand-in.c")).arg("-lpam").status();
        if !built.is_ok_and(|s| s.success()) {
            eprintln!("skipped: needs a C compiler and PAM's headers");
            return None;
        }
        let confdir = dir.join("pam.d");
        std::fs::create_dir_all(&confdir).unwrap();
        let ours = format!("{} helper={helper}", module.display());
        std::fs::write(confdir.join("rivet-lockbox-test"), format!("auth required {s}\nauth optional {ours}\naccount required {s}\nsession required {s}\nsession optional {ours}\npassword required {s}\npassword optional {ours}\n", s = stand_in.display())).unwrap();
        // SAFETY: getpwuid on our own uid; the name is copied before anything else calls it.
        let user = unsafe { CStr::from_ptr((*libc::getpwuid(libc::getuid())).pw_name) }.to_owned();
        let env = [("HOME", bus.dir.join("home")), ("XDG_DATA_HOME", bus.dir.join("data")), ("XDG_CONFIG_HOME", bus.dir.join("config")), ("XDG_RUNTIME_DIR", bus.dir.join("runtime"))]
            .iter()
            .map(|(k, v)| CString::new(format!("{k}={}", v.display())).unwrap())
            .chain(std::iter::once(CString::new(format!("DBUS_SESSION_BUS_ADDRESS={}", bus.address)).unwrap()))
            .collect();
        Some(Self { confdir, start, user, env })
    }

    /// Runs the stack with these answers to its password prompts: what one step returned.
    fn run(&self, answers: &[&str], step: impl FnOnce(*mut c_void) -> c_int) -> c_int {
        let mut answers = Answers(answers.iter().map(|a| CString::new(*a).unwrap()).collect());
        let conv = Conv { conv: converse, data: &mut answers as *mut Answers as *mut c_void };
        let confdir = CString::new(self.confdir.to_str().unwrap()).unwrap();
        let mut h: *mut c_void = std::ptr::null_mut();
        // SAFETY: everything passed lives until pam_end below.
        let r = unsafe { (self.start)(c"rivet-lockbox-test".as_ptr(), self.user.as_ptr(), &conv, confdir.as_ptr(), &mut h) };
        assert_eq!(r, PAM_SUCCESS, "pam_start_confdir");
        for e in &self.env {
            unsafe { pam_putenv(h, e.as_ptr()) };
        }
        let r = step(h);
        unsafe { pam_end(h, r) };
        r
    }

    /// A login: authenticate, open the session, close it.
    fn login(&self, password: &str) -> c_int {
        self.run(&[password], |h| unsafe {
            let r = pam_authenticate(h, 0);
            if r != PAM_SUCCESS {
                return r;
            }
            let r = pam_open_session(h, 0);
            pam_close_session(h, 0);
            r
        })
    }

    fn change(&self, old: &str, new: &str) -> c_int {
        self.run(&[old, new], |h| unsafe { pam_chauthtok(h, 0) })
    }
}

fn module() -> Option<PathBuf> {
    let so = Path::new(BIN).parent()?.join("libpam_rivet_lockbox.so");
    if so.is_file() {
        Some(so)
    } else {
        eprintln!("skipped: build pam-rivet-lockbox first (cargo build -p pam-rivet-lockbox)");
        None
    }
}

fn login_state(bus: &Bus) -> String {
    let out = bus.lockbox(&["status"]);
    String::from_utf8_lossy(&out.stdout).lines().find(|l| l.starts_with("login\t")).unwrap_or("").to_string()
}

fn wait_for_login(bus: &Bus, state: &str) {
    let start = Instant::now();
    while !login_state(bus).ends_with(state) {
        assert!(start.elapsed() < Duration::from_secs(20), "login never became {state}: {:?}", login_state(bus));
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Waits long enough for a hand-off that's going to happen to have happened, then checks it
/// didn't.
fn stays(bus: &Bus, state: &str) {
    std::thread::sleep(Duration::from_secs(3));
    assert!(login_state(bus).ends_with(state), "{:?}", login_state(bus));
}

#[test]
fn the_login_password_unlocks_the_keyring_and_follows_a_password_change() {
    let Some(module) = module() else { return };
    let Some(mut bus) = Bus::new("pam") else { return };
    let Some(pam) = Pam::new(&bus, &module, BIN) else { return };
    bus.start();

    // The first login makes the login collection with the login password, unlocked.
    assert_eq!(pam.login("first-password"), PAM_SUCCESS);
    wait_for_login(&bus, "unlocked");
    assert!(bus.dir.join("data/rivet-lockbox/login.lockbox").is_file());
    bus.answers(&[]);
    let out = bus.secret_tool(&["store", "--label", "kept", "k", "v"], Some("kept-secret"));
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    // Locked, a login with the same password unlocks it again.
    bus.lockbox(&["lock"]);
    wait_for_login(&bus, "locked");
    assert_eq!(pam.login("first-password"), PAM_SUCCESS);
    wait_for_login(&bus, "unlocked");

    // A login whose password doesn't open it still goes ahead, and leaves it locked.
    bus.lockbox(&["lock"]);
    assert_eq!(pam.login("not-the-keyring-password"), PAM_SUCCESS);
    stays(&bus, "locked");

    // The login password changes: the keyring follows, and its secrets are still there.
    assert_eq!(pam.change("first-password", "second-password"), PAM_SUCCESS);
    // The old password opens nothing left in the folder, the backup included.
    for name in ["login.lockbox", "login.lockbox.bak"] {
        let bytes = std::fs::read(bus.dir.join("data/rivet-lockbox").join(name)).unwrap();
        let sealed = rivet_lockbox_store::Sealed::parse(&bytes).unwrap();
        assert!(sealed.unlock(b"first-password").is_err(), "{name}");
        assert!(sealed.unlock(b"second-password").is_ok(), "{name}");
    }
    assert_eq!(pam.login("first-password"), PAM_SUCCESS);
    stays(&bus, "locked");
    assert_eq!(pam.login("second-password"), PAM_SUCCESS);
    wait_for_login(&bus, "unlocked");
    assert_eq!(bus.lookup(&["k", "v"]).as_deref(), Some("kept-secret"));

    // A change from an old password the keyring doesn't have leaves it as it was.
    assert_eq!(pam.change("wrong-old-password", "third-password"), PAM_SUCCESS);
    bus.lockbox(&["lock"]);
    assert_eq!(pam.login("third-password"), PAM_SUCCESS);
    stays(&bus, "locked");
    assert_eq!(pam.login("second-password"), PAM_SUCCESS);
    wait_for_login(&bus, "unlocked");
}

#[test]
fn a_missing_helper_never_stops_a_login() {
    let Some(module) = module() else { return };
    let Some(bus) = Bus::new("pam-missing") else { return };
    let Some(pam) = Pam::new(&bus, &module, "/nonexistent/rivet-lockbox") else { return };
    assert_eq!(pam.login("any-password"), PAM_SUCCESS);
    assert_eq!(pam.change("any-password", "another-password"), PAM_SUCCESS);
    // And no keyring was made anywhere.
    assert!(!bus.dir.join("data/rivet-lockbox").exists());
}
