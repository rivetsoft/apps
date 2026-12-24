//! Checking the person's password with PAM, as the lock screen does (Rivet Greeter signs in
//! through greetd instead). PAM is called directly (libpam), on a thread of the caller's
//! choosing: it can take seconds (a wrong password waits on purpose).
//!
//! The PAM service is `rivet-shell` when its file exists (for anyone who wants their own
//! rules), else `login` on Linux, which every distribution has. FreeBSD's `login` starts with
//! `auth sufficient pam_self.so`, which lets in anyone who already is that user, and its
//! pam_unix can't read the password hashes for an ordinary user; there the service is
//! `unix-selfauth`, from the unix-selfauth-helper package, whose small setuid helper checks the
//! person's own password, as Linux-PAM's unix_chkpwd does (swaylock uses it too). A lock screen
//! that lets a wrong password through is worse than none, so the lock screen only locks when
//! `trusted` says so:
//! - the system is Linux or FreeBSD (OpenPAM: the same calls, other numbers for the errors);
//! - the service's auth lines, with every file they include, name no module that lets a
//!   password through unchecked (`walk`);
//! - a made-up password is refused (`probe`), once per boot and stack (the mark in the runtime
//!   folder). Not for a stack that asks for a finger, a face or a key, which the probe would
//!   wait on or could pass, nor for one that counts failed tries (pam_faillock, pam_tally):
//!   the tally file is the person's own, so a probe would be a failure on their account,
//!   one step nearer to being locked out of it. Those rely on the lines alone.
//!
//! An account with no password (pam_unix's `nullok`) fails the probe too: any password would
//! unlock it, so there's nothing for a lock screen to ask.
//!
//! `check` reads the stack again on every try, so a stack changed while locked fails closed.

use rivet_i18n::t;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::{Path, PathBuf};

const PAM_SUCCESS: c_int = 0;
const PAM_BUF_ERR: c_int = 5;
#[cfg(not(target_os = "freebsd"))]
const PAM_AUTH_ERR: c_int = 7;
#[cfg(not(target_os = "freebsd"))]
const PAM_CONV_ERR: c_int = 19;
// OpenPAM numbers its errors as XSSO does.
#[cfg(target_os = "freebsd")]
const PAM_AUTH_ERR: c_int = 9;
#[cfg(target_os = "freebsd")]
const PAM_CONV_ERR: c_int = 6;
const PAM_PROMPT_ECHO_OFF: c_int = 1;
const PAM_PROMPT_ECHO_ON: c_int = 2;
const PAM_ERROR_MSG: c_int = 3;
const PAM_TEXT_INFO: c_int = 4;

#[repr(C)]
struct PamMessage {
    msg_style: c_int,
    msg: *const c_char,
}

#[repr(C)]
struct PamResponse {
    resp: *mut c_char,
    resp_retcode: c_int,
}

type ConvFn = extern "C" fn(c_int, *mut *const PamMessage, *mut *mut PamResponse, *mut c_void) -> c_int;

#[repr(C)]
struct PamConv {
    conv: ConvFn,
    appdata_ptr: *mut c_void,
}

#[link(name = "pam")]
unsafe extern "C" {
    fn pam_start(service: *const c_char, user: *const c_char, conv: *const PamConv, pamh: *mut *mut c_void) -> c_int;
    fn pam_authenticate(pamh: *mut c_void, flags: c_int) -> c_int;
    fn pam_end(pamh: *mut c_void, status: c_int) -> c_int;
    fn pam_strerror(pamh: *mut c_void, errnum: c_int) -> *const c_char;
}

/// What the conversation answers with, and the messages PAM shows along the way.
struct Talk {
    user: CString,
    password: CString,
    said: Vec<String>,
}

extern "C" fn converse(n: c_int, msgs: *mut *const PamMessage, out: *mut *mut PamResponse, data: *mut c_void) -> c_int {
    if n <= 0 || msgs.is_null() || out.is_null() || data.is_null() {
        return PAM_CONV_ERR;
    }
    // SAFETY: `data` is the Talk that check() handed to pam_start, alive for the whole call;
    // `msgs` holds `n` messages (an array of pointers, in Linux-PAM and OpenPAM alike).
    let talk = unsafe { &mut *(data as *mut Talk) };
    let replies = unsafe { libc::calloc(n as usize, std::mem::size_of::<PamResponse>()) } as *mut PamResponse;
    if replies.is_null() {
        return PAM_BUF_ERR;
    }
    for i in 0..n as usize {
        let m = unsafe { &**msgs.add(i) };
        let text = if m.msg.is_null() { String::new() } else { unsafe { CStr::from_ptr(m.msg) }.to_string_lossy().into_owned() };
        let answer: Option<&CStr> = match m.msg_style {
            PAM_PROMPT_ECHO_OFF => Some(&talk.password),
            PAM_PROMPT_ECHO_ON => Some(&talk.user),
            PAM_ERROR_MSG | PAM_TEXT_INFO => {
                if !text.trim().is_empty() {
                    talk.said.push(text.trim().to_string());
                }
                None
            }
            _ => {
                unsafe { free_replies(replies, i) };
                return PAM_CONV_ERR;
            }
        };
        if let Some(a) = answer {
            // PAM frees the answers itself, with free(): they must come from malloc.
            let dup = unsafe { libc::strdup(a.as_ptr()) };
            if dup.is_null() {
                unsafe { free_replies(replies, i) };
                return PAM_BUF_ERR;
            }
            unsafe { (*replies.add(i)).resp = dup };
        }
    }
    unsafe { *out = replies };
    PAM_SUCCESS
}

/// Free the first `n` answers (wiping the password first) and the array.
unsafe fn free_replies(replies: *mut PamResponse, n: usize) {
    for i in 0..n {
        let r = unsafe { (*replies.add(i)).resp };
        if !r.is_null() {
            unsafe {
                let len = libc::strlen(r);
                std::ptr::write_bytes(r, 0, len);
                libc::free(r as *mut c_void);
            }
        }
    }
    unsafe { libc::free(replies as *mut c_void) };
}

type StartConfdir = unsafe extern "C" fn(*const c_char, *const c_char, *const PamConv, *const c_char, *mut *mut c_void) -> c_int;

/// Where Linux-PAM looks for a service's file: /etc, the vendor folders distributions build it
/// with (openSUSE, Solus, Clear Linux), and its own.
#[cfg(not(target_os = "freebsd"))]
const PAM_DIRS: &[&str] = &["/etc/pam.d", "/usr/etc/pam.d", "/usr/share/defaults/etc/pam.d", "/usr/lib/pam.d", "/usr/share/pam.d"];
/// Where OpenPAM looks: the base system's, then the packages'.
#[cfg(target_os = "freebsd")]
const PAM_DIRS: &[&str] = &["/etc/pam.d", "/usr/local/etc/pam.d"];

/// FreeBSD's service for checking one's own password (security/unix-selfauth-helper).
const SELFAUTH: &str = "unix-selfauth";

/// Modules that ask for something other than the password: a finger, a face, a key.
const OTHER_FACTORS: [&str; 6] = ["pam_fprintd", "pam_howdy", "pam_u2f", "pam_yubico", "pam_p11", "pam_pkcs11"];

/// Modules that count failed tries and lock the account after a few.
const COUNTERS: [&str; 3] = ["pam_faillock", "pam_tally", "pam_tally2"];

/// Why the lock screen won't lock with this system's password check.
#[derive(Debug, Clone, PartialEq)]
pub enum Untrusted {
    /// Neither Linux nor FreeBSD: nothing here checks the password for an ordinary user.
    System,
    /// The service's file, or one it includes, isn't there (or includes go round too deep).
    Missing(String),
    /// An auth line lets a password through unchecked.
    Hole { module: String, file: PathBuf },
    /// A made-up password got through.
    Probe,
    /// PAM wouldn't start.
    Broken(String),
}

impl Untrusted {
    /// What to tell the person.
    pub fn says(&self) -> &'static str {
        match self {
            Untrusted::System => t!("auth-the-lock-screen-cant-check-passwords-on-this-sys"),
            Untrusted::Missing(_) | Untrusted::Broken(_) => t!("auth-the-lock-screen-cant-find-this-systems-password"),
            Untrusted::Hole { .. } | Untrusted::Probe => t!("auth-this-systems-password-check-lets-wrong-passwords"),
        }
    }

    /// What to write to the log.
    pub fn detail(&self, service: &str) -> String {
        match self {
            Untrusted::System => format!("PAM on {} doesn't check passwords for an ordinary user", std::env::consts::OS),
            Untrusted::Missing(name) => format!("PAM service {service}: no file for {name:?} in {}", PAM_DIRS.join(", ")),
            Untrusted::Hole { module, file } => format!("PAM service {service}: {} has an auth line with {module}, which lets a password through unchecked", file.display()),
            Untrusted::Probe => format!("PAM service {service} accepted a made-up password"),
            Untrusted::Broken(e) => format!("PAM service {service}: {e}"),
        }
    }
}

/// A service's auth lines and everything they include: the files read, and whether one asks
/// for something other than the password.
#[derive(Default)]
struct Stack {
    files: Vec<(PathBuf, Vec<u8>)>,
    other_factor: bool,
    counts_failures: bool,
}

impl Stack {
    /// Whether a made-up password may be tried on it: it neither waits on another factor nor
    /// counts the try against the account.
    fn probe_safe(&self) -> bool {
        !self.other_factor && !self.counts_failures
    }
}

fn pam_dirs() -> Vec<PathBuf> {
    PAM_DIRS.iter().map(PathBuf::from).collect()
}

fn find(dirs: &[PathBuf], name: &str) -> Option<PathBuf> {
    if name.starts_with('/') {
        let p = PathBuf::from(name);
        return p.is_file().then_some(p);
    }
    if name.is_empty() || name.contains('/') {
        return None;
    }
    dirs.iter().map(|d| d.join(name)).find(|p| p.is_file())
}

fn read_stack(dirs: &[PathBuf], service: &str, root: bool) -> Result<Stack, Untrusted> {
    let mut stack = Stack::default();
    walk(dirs, service, root, &mut stack, 0)?;
    Ok(stack)
}

/// Read one file of the stack, following `include`, `substack` and `@include`.
fn walk(dirs: &[PathBuf], name: &str, root: bool, stack: &mut Stack, depth: usize) -> Result<(), Untrusted> {
    if depth > 16 {
        return Err(Untrusted::Missing(name.to_string()));
    }
    let file = find(dirs, name).ok_or_else(|| Untrusted::Missing(name.to_string()))?;
    if stack.files.iter().any(|(f, _)| *f == file) {
        return Ok(());
    }
    let bytes = std::fs::read(&file).map_err(|_| Untrusted::Missing(name.to_string()))?;
    let text = String::from_utf8_lossy(&bytes).replace("\\\n", " ");
    stack.files.push((file.clone(), bytes));
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("");
        if line.split_whitespace().any(|w| COUNTERS.contains(&w.rsplit('/').next().unwrap_or(w).trim_end_matches(".so"))) {
            stack.counts_failures = true;
        }
        let mut words = line.split_whitespace();
        let Some(kind) = words.next() else { continue };
        if kind == "@include" {
            if let Some(n) = words.next() {
                walk(dirs, n, root, stack, depth + 1)?;
            }
            continue;
        }
        if !kind.trim_start_matches('-').eq_ignore_ascii_case("auth") {
            continue;
        }
        let Some(mut control) = words.next().map(str::to_string) else { continue };
        if control.starts_with('[') {
            while !control.ends_with(']') {
                let Some(w) = words.next() else { break };
                control.push(' ');
                control.push_str(w);
            }
        }
        let Some(module) = words.next() else { continue };
        if control == "include" || control == "substack" {
            walk(dirs, module, root, stack, depth + 1)?;
            continue;
        }
        let base = module.rsplit('/').next().unwrap_or(module).trim_end_matches(".so");
        let ends_on_success = control == "sufficient" || (control.starts_with('[') && control.contains("success=done"));
        // pam_u2f's nouserok lets in anyone who has no key registered.
        let no_key_ok = base == "pam_u2f" && ends_on_success && words.any(|w| w == "nouserok");
        if base == "pam_self" || (base == "pam_rootok" && root) || (base == "pam_permit" && ends_on_success) || no_key_ok {
            return Err(Untrusted::Hole { module: base.to_string(), file });
        }
        if OTHER_FACTORS.contains(&base) {
            stack.other_factor = true;
        }
    }
    Ok(())
}

fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

/// The PAM service to use.
pub fn service() -> &'static str {
    pick_service(&pam_dirs(), cfg!(target_os = "freebsd"))
}

fn pick_service(dirs: &[PathBuf], freebsd: bool) -> &'static str {
    if find(dirs, "rivet-shell").is_some() {
        "rivet-shell"
    } else if freebsd {
        SELFAUTH
    } else {
        "login"
    }
}

pub use rivet_lockscreen::login_name;

/// The checks that cost nothing: the system, and the stack's lines.
fn stack_ok() -> Result<Stack, Untrusted> {
    if !cfg!(any(target_os = "linux", target_os = "freebsd")) {
        return Err(Untrusted::System);
    }
    read_stack(&pam_dirs(), service(), is_root())
}

/// Whether the lock screen could lock here, from the stack's lines alone (no probe, so it's
/// quick): where it can't, the shell offers no Lock (FreeBSD without unix-selfauth-helper).
#[cfg(target_os = "freebsd")]
pub fn usable() -> bool {
    stack_ok().is_ok()
}

/// Whether the lock screen may lock with this system's password check. Blocks for a couple of
/// seconds the first time in a boot (the probe's wrong password waits, as PAM does).
pub fn trusted() -> Result<(), Untrusted> {
    let stack = stack_ok()?;
    let service = service();
    let user = login_name();
    let mark = std::env::var_os("XDG_RUNTIME_DIR").map(|d| PathBuf::from(d).join("rivet-shell.pam-probed"));
    decide(&stack, service, &user, mark, || probe(service, None, &user))
}

/// The probe's part of `trusted`, for a stack whose lines passed: `probe` runs only when the
/// stack is safe to probe and the mark doesn't already hold this stack.
fn decide(stack: &Stack, service: &str, user: &str, mark: Option<PathBuf>, probe: impl FnOnce() -> Result<bool, String>) -> Result<(), Untrusted> {
    if !stack.probe_safe() {
        return Ok(());
    }
    let key = probe_key(service, user, stack);
    if mark.as_ref().and_then(|m| std::fs::read_to_string(m).ok()).is_some_and(|k| k.trim() == key) {
        return Ok(());
    }
    match probe() {
        Ok(true) => {
            if let Some(m) = mark {
                let _ = std::fs::write(m, key);
            }
            Ok(())
        }
        Ok(false) => Err(Untrusted::Probe),
        Err(e) => Err(Untrusted::Broken(e)),
    }
}

/// What the probe's mark holds: the service, the person and every file of the stack.
fn probe_key(service: &str, user: &str, stack: &Stack) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (service, user, unsafe { libc::geteuid() }).hash(&mut h);
    for (f, b) in &stack.files {
        (f, b).hash(&mut h);
    }
    format!("{:016x}", h.finish())
}

/// A password nobody has: random, with a control character no one types.
fn made_up() -> String {
    use std::io::Read;
    let mut b = [0u8; 16];
    if std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b)).is_err() {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or_default();
        b = (t ^ ((std::process::id() as u128) << 64)).to_le_bytes();
    }
    format!("\u{1}rivet-{}", b.iter().map(|x| format!("{x:02x}")).collect::<String>())
}

/// Whether `service` refuses a made-up password for `user` (`Ok(true)`).
fn probe(service: &str, confdir: Option<&Path>, user: &str) -> Result<bool, String> {
    Ok(authenticate(service, confdir, user, &made_up())?.code != PAM_SUCCESS)
}

/// What PAM answered.
struct Outcome {
    code: c_int,
    why: String,
    said: Vec<String>,
}

fn wipe(talk: &mut Talk) {
    let mut bytes = std::mem::take(&mut talk.password).into_bytes_with_nul();
    bytes.iter_mut().for_each(|b| *b = 0);
}

/// One pam_authenticate with `service` (read from `confdir` when given, for tests).
fn authenticate(service: &str, confdir: Option<&Path>, user: &str, password: &str) -> Result<Outcome, String> {
    let service = CString::new(service).map_err(|_| "bad service name".to_string())?;
    let user_c = CString::new(user).map_err(|_| "bad user name".to_string())?;
    let mut pw = password.as_bytes().to_vec();
    pw.retain(|b| *b != 0);
    let mut talk = Box::new(Talk { user: user_c.clone(), password: CString::new(pw).unwrap_or_default(), said: Vec::new() });
    let conv = PamConv { conv: converse, appdata_ptr: &mut *talk as *mut Talk as *mut c_void };
    let mut h: *mut c_void = std::ptr::null_mut();
    let r = match confdir {
        None => unsafe { pam_start(service.as_ptr(), user_c.as_ptr(), &conv, &mut h) },
        Some(dir) => {
            use std::os::unix::ffi::OsStrExt;
            let dir = CString::new(dir.as_os_str().as_bytes()).map_err(|_| "bad folder name".to_string())?;
            let f = unsafe { libc::dlsym(libc::RTLD_DEFAULT, c"pam_start_confdir".as_ptr()) };
            if f.is_null() {
                wipe(&mut talk);
                return Err("this PAM has no pam_start_confdir".into());
            }
            let start: StartConfdir = unsafe { std::mem::transmute::<*mut c_void, StartConfdir>(f) };
            unsafe { start(service.as_ptr(), user_c.as_ptr(), &conv, dir.as_ptr(), &mut h) }
        }
    };
    if r != PAM_SUCCESS || h.is_null() {
        wipe(&mut talk);
        return Err(format!("pam_start failed ({r})"));
    }
    let code = unsafe { pam_authenticate(h, 0) };
    let why = if code == PAM_SUCCESS {
        String::new()
    } else {
        let s = unsafe { pam_strerror(h, code) };
        if s.is_null() { String::new() } else { unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned() }
    };
    unsafe { pam_end(h, code) };
    wipe(&mut talk);
    Ok(Outcome { code, why, said: std::mem::take(&mut talk.said) })
}

/// Whether `password` is `user`'s. Err holds what to tell them (PAM's own words when it had
/// any). Blocks: a wrong password takes a couple of seconds. Refuses every password when the
/// stack can't be trusted.
pub fn check(user: &str, password: &str) -> Result<(), String> {
    if let Err(u) = stack_ok() {
        eprintln!("rivet-shell lock: {}", u.detail(service()));
        return Err(u.says().into());
    }
    let out = authenticate(service(), None, user, password).map_err(|_| t!("auth-couldnt-check-the-password-try-again").to_string())?;
    match out.code {
        PAM_SUCCESS => Ok(()),
        // Authentication failure: the plain words; anything else, what PAM said.
        PAM_AUTH_ERR => Err(out.said.last().cloned().unwrap_or_else(|| rivet_lockscreen::wrong_password().into())),
        _ => Err(out.said.last().cloned().unwrap_or(out.why)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A folder of PAM files for one test.
    fn pam_dir(files: &[(&str, &str)]) -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!("rivet-shell-pam-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for (name, text) in files {
            std::fs::write(d.join(name), text).unwrap();
        }
        d
    }

    fn scan(files: &[(&str, &str)], root: bool) -> Result<Stack, Untrusted> {
        read_stack(&[pam_dir(files)], "login", root)
    }

    fn hole(r: Result<Stack, Untrusted>) -> Option<String> {
        match r {
            Err(Untrusted::Hole { module, .. }) => Some(module),
            _ => None,
        }
    }

    /// FreeBSD 15.2's /etc/pam.d/login, comments left out.
    const FREEBSD_LOGIN: &str = "auth\t\tsufficient\tpam_self.so\t\tno_warn\nauth\t\tinclude\t\tsystem\naccount\t\trequisite\tpam_securetty.so\naccount\t\trequired\tpam_nologin.so\naccount\t\tinclude\t\tsystem\nsession\t\tinclude\t\tsystem\npassword\tinclude\t\tsystem\n";
    const FREEBSD_SYSTEM: &str = "auth\t\trequired\tpam_unix.so\t\tno_warn try_first_pass nullok\naccount\t\trequired\tpam_login_access.so\naccount\t\trequired\tpam_unix.so\nsession\t\trequired\tpam_lastlog.so\t\tno_fail\nsession         required        pam_xdg.so\npassword\trequired\tpam_unix.so\t\tno_warn try_first_pass\n";

    #[test]
    fn freebsds_login_lets_anyone_through() {
        assert_eq!(hole(scan(&[("login", FREEBSD_LOGIN), ("system", FREEBSD_SYSTEM)], false)).as_deref(), Some("pam_self"));
    }

    #[test]
    fn arch_login_is_trusted() {
        let files = [
            ("login", "#%PAM-1.0\nauth       requisite    pam_nologin.so\nauth       include      system-local-login\naccount    include      system-local-login\n"),
            ("system-local-login", "auth      include   system-login\n"),
            ("system-login", "auth       required   pam_shells.so\nauth       requisite  pam_nologin.so\nauth       include    system-auth\n"),
            (
                "system-auth",
                "auth       required                    pam_faillock.so      preauth\n-auth      [success=2 default=ignore]  pam_systemd_home.so\nauth       [success=1 default=bad]     pam_unix.so          try_first_pass nullok\nauth       [default=die]               pam_faillock.so      authfail\nauth       optional                    pam_permit.so\nauth       required                    pam_env.so\naccount    optional                    pam_permit.so\nsession    optional                    pam_permit.so\n",
            ),
        ];
        let s = scan(&files, false).expect("trusted");
        assert_eq!(s.files.len(), 4);
        assert!(!s.other_factor);
    }

    #[test]
    fn debian_include_is_followed() {
        let common = "auth\t[success=1 default=ignore]\tpam_unix.so nullok\nauth\trequisite\t\t\tpam_deny.so\nauth\trequired\t\t\tpam_permit.so\n";
        assert!(scan(&[("login", "auth optional pam_faildelay.so delay=3000000\n@include common-auth\n"), ("common-auth", common)], false).is_ok());
        assert_eq!(hole(scan(&[("login", "@include common-auth\n"), ("common-auth", "auth sufficient pam_permit.so\n")], false)).as_deref(), Some("pam_permit"));
    }

    #[test]
    fn substack_is_followed_into_a_hole() {
        let r = scan(&[("login", "auth substack system-auth\n"), ("system-auth", "auth [success=done default=ignore] /usr/lib/security/pam_permit.so\n")], false);
        assert_eq!(hole(r).as_deref(), Some("pam_permit"));
    }

    /// security/unix-selfauth-helper's service, and swaylock's on FreeBSD, which includes it.
    const SELFAUTH_FILE: &str = "auth\t\trequired\tpam_exec.so\t\treturn_prog_exit_status expose_authtok /usr/local/libexec/unix-selfauth-helper\n";

    #[test]
    fn freebsds_selfauth_is_trusted() {
        let d = pam_dir(&[("login", FREEBSD_LOGIN), ("system", FREEBSD_SYSTEM), (SELFAUTH, SELFAUTH_FILE)]);
        let dirs = [d];
        assert_eq!(pick_service(&dirs, true), SELFAUTH);
        assert_eq!(pick_service(&dirs, false), "login");
        let s = read_stack(&dirs, SELFAUTH, false).expect("trusted");
        assert!(s.probe_safe());
        let own = pam_dir(&[("rivet-shell", "auth include unix-selfauth\n"), (SELFAUTH, SELFAUTH_FILE)]);
        assert_eq!(pick_service(std::slice::from_ref(&own), true), "rivet-shell");
        assert!(read_stack(&[own], "rivet-shell", false).is_ok());
        assert!(matches!(read_stack(&[pam_dir(&[("login", FREEBSD_LOGIN)])], SELFAUTH, false), Err(Untrusted::Missing(_))), "no helper installed");
    }

    #[test]
    fn rootok_only_counts_for_root() {
        let files = [("login", "auth sufficient pam_rootok.so\nauth required pam_unix.so\n")];
        assert!(scan(&files, false).is_ok());
        assert_eq!(hole(scan(&files, true)).as_deref(), Some("pam_rootok"));
    }

    #[test]
    fn a_missing_file_is_untrusted() {
        assert!(matches!(scan(&[("other", "auth required pam_deny.so\n")], false), Err(Untrusted::Missing(_))));
        assert!(matches!(scan(&[("login", "auth include system-auth\n")], false), Err(Untrusted::Missing(n)) if n == "system-auth"));
    }

    #[test]
    fn only_auth_lines_count() {
        assert!(scan(&[("login", "account sufficient pam_permit.so\nsession sufficient pam_self.so\n# auth sufficient pam_self.so\nauth required pam_unix.so # pam_self.so\n")], false).is_ok());
        assert_eq!(hole(scan(&[("login", "auth \\\n  sufficient pam_self.so\n")], false)).as_deref(), Some("pam_self"));
        assert_eq!(hole(scan(&[("login", "-auth sufficient pam_self.so\n")], false)).as_deref(), Some("pam_self"));
    }

    #[test]
    fn include_loops_end() {
        assert!(scan(&[("login", "auth include a\n"), ("a", "auth include login\nauth required pam_unix.so\n")], false).is_ok());
    }

    #[test]
    fn another_factor_is_noticed() {
        assert!(scan(&[("login", "auth sufficient pam_fprintd.so\nauth required pam_unix.so\n")], false).unwrap().other_factor);
    }

    /// `decide` with a probe that records whether it ran and answers `refused`.
    fn decided(files: &[(&str, &str)], mark: Option<PathBuf>, refused: bool) -> (Result<(), Untrusted>, bool) {
        let stack = scan(files, false).expect("the lines pass");
        let ran = std::cell::Cell::new(false);
        let r = decide(&stack, "login", "me", mark, || {
            ran.set(true);
            Ok(refused)
        });
        (r, ran.get())
    }

    #[test]
    fn a_stack_that_counts_failures_is_never_probed() {
        let fedora = [
            ("login", "auth       substack     system-auth\naccount    required     pam_nologin.so\n"),
            (
                "system-auth",
                "auth        required      pam_env.so\nauth        required      pam_faillock.so preauth silent\nauth        sufficient    pam_unix.so nullok\nauth        [default=die] pam_faillock.so authfail\nauth        required      pam_deny.so\naccount     required      pam_faillock.so\n",
            ),
        ];
        assert_eq!(decided(&fedora, None, false), (Ok(()), false));
        let tally = [("login", "auth required pam_tally2.so deny=3 onerr=fail\nauth required pam_unix.so\n")];
        assert_eq!(decided(&tally, None, false), (Ok(()), false));
        let account_only = [("login", "auth required pam_unix.so\naccount required /usr/lib/security/pam_faillock.so\n")];
        assert_eq!(decided(&account_only, None, false), (Ok(()), false));
    }

    #[test]
    fn a_stack_with_another_factor_locks_without_a_probe() {
        for module in ["pam_fprintd.so", "pam_u2f.so cue", "/lib/security/pam_howdy.so"] {
            let files = [("login", format!("auth sufficient {module}\nauth required pam_unix.so try_first_pass nullok\n"))];
            let files: Vec<(&str, &str)> = files.iter().map(|(a, b)| (*a, b.as_str())).collect();
            assert_eq!(decided(&files, None, false), (Ok(()), false), "{module}");
        }
    }

    #[test]
    fn u2f_without_a_key_is_a_hole() {
        assert_eq!(hole(scan(&[("login", "auth sufficient pam_u2f.so cue nouserok\nauth required pam_unix.so\n")], false)).as_deref(), Some("pam_u2f"));
        assert!(scan(&[("login", "auth required pam_u2f.so nouserok\nauth required pam_unix.so\n")], false).is_ok());
    }

    #[test]
    fn a_plain_stack_is_probed_once() {
        let dir = pam_dir(&[("login", "auth required pam_unix.so\n")]);
        let mark = dir.join("probed");
        let run = |refused: bool| {
            let stack = read_stack(std::slice::from_ref(&dir), "login", false).expect("the lines pass");
            let ran = std::cell::Cell::new(false);
            let r = decide(&stack, "login", "me", Some(mark.clone()), || {
                ran.set(true);
                Ok(refused)
            });
            (r, ran.get())
        };
        assert_eq!(run(false), (Err(Untrusted::Probe), true));
        assert!(!mark.exists(), "a failed probe leaves no mark");
        assert_eq!(run(true), (Ok(()), true));
        assert_eq!(run(false), (Ok(()), false), "the mark holds it");
        std::fs::write(dir.join("login"), "auth required pam_unix.so nullok\n").unwrap();
        assert_eq!(run(false), (Err(Untrusted::Probe), true), "a changed stack is probed again");
    }

    #[test]
    fn the_probe_password_is_new_each_time() {
        let (a, b) = (made_up(), made_up());
        assert_ne!(a, b);
        assert!(a.starts_with('\u{1}') && a.len() > 30);
    }

    /// Real PAM, with a stack from a folder of the test's own (Linux-PAM's pam_start_confdir).
    #[cfg(target_os = "linux")]
    fn with_stack(stack: &str) -> Option<PathBuf> {
        let d = pam_dir(&[("rivet-shell-test", stack)]);
        let f = unsafe { libc::dlsym(libc::RTLD_DEFAULT, c"pam_start_confdir".as_ptr()) };
        if f.is_null() {
            eprintln!("skipped: this PAM has no pam_start_confdir");
            return None;
        }
        Some(d)
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_wrong_password_is_refused() {
        for stack in ["auth required pam_unix.so nodelay\n", "auth required pam_deny.so\n"] {
            let Some(d) = with_stack(stack) else { return };
            let out = authenticate("rivet-shell-test", Some(&d), &login_name(), &made_up()).expect("PAM starts");
            assert_ne!(out.code, PAM_SUCCESS, "{stack}");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_probe_catches_a_stack_that_lets_anyone_through() {
        let Some(open) = with_stack("auth sufficient pam_permit.so\nauth required pam_deny.so\n") else { return };
        assert_eq!(probe("rivet-shell-test", Some(&open), &login_name()), Ok(false));
        let Some(shut) = with_stack("auth required pam_unix.so nodelay\n") else { return };
        assert_eq!(probe("rivet-shell-test", Some(&shut), &login_name()), Ok(true));
    }

    #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
    #[test]
    fn other_systems_never_lock() {
        assert_eq!(trusted(), Err(Untrusted::System));
        assert!(check(&login_name(), &made_up()).is_err());
        assert!(check(&login_name(), "").is_err());
    }

    /// FreeBSD's own login service: the hole the static check finds is real, and the probe
    /// would catch it too.
    #[cfg(target_os = "freebsd")]
    #[test]
    fn freebsds_own_login_lets_a_wrong_password_through() {
        if !Path::new("/etc/pam.d/login").exists() {
            return;
        }
        assert_eq!(hole(read_stack(&[PathBuf::from("/etc/pam.d")], "login", is_root())).as_deref(), Some("pam_self"));
        assert_eq!(probe("login", None, &login_name()), Ok(false), "pam_self lets a made-up password through");
    }

    /// With unix-selfauth-helper installed, its service refuses a made-up password, and a lock
    /// screen may lock with it.
    #[cfg(target_os = "freebsd")]
    #[test]
    fn freebsds_selfauth_refuses_a_wrong_password() {
        if find(&pam_dirs(), SELFAUTH).is_none() || is_root() {
            eprintln!("skipped: no unix-selfauth service, or running as root");
            return;
        }
        assert!(read_stack(&pam_dirs(), SELFAUTH, false).is_ok());
        assert_eq!(probe(SELFAUTH, None, &login_name()), Ok(true));
    }

    /// Runs PAM for real with the system's own stack (and leaves a failed try in the journal):
    /// `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn wrong_password_fails() {
        let r = check(&login_name(), &made_up());
        assert!(r.is_err());
        assert!(!login_name().is_empty());
    }
}
