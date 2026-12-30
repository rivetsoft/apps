use std::ffi::{CStr, CString, c_char, c_int, c_void};

const PAM_SUCCESS: c_int = 0;
const PAM_IGNORE: c_int = 25;
const PAM_AUTHTOK: c_int = 6;
const PAM_OLDAUTHTOK: c_int = 7;
const PAM_USER: c_int = 2;
const PAM_PRELIM_CHECK: c_int = 0x4000;
const PAM_UPDATE_AUTHTOK: c_int = 0x2000;
const DATA: &CStr = c"rivet_lockbox_password";
/// Where the program is looked for when the PAM line names none: a package's place, then
/// install.sh's.
const HELPERS: &[&str] = &["/usr/bin/rivet-lockbox", "/usr/local/bin/rivet-lockbox"];

#[link(name = "pam")]
unsafe extern "C" {
    fn pam_get_item(pamh: *const c_void, item_type: c_int, item: *mut *const c_void) -> c_int;
    fn pam_set_data(pamh: *mut c_void, name: *const c_char, data: *mut c_void, cleanup: Option<extern "C" fn(*mut c_void, *mut c_void, c_int)>) -> c_int;
    fn pam_get_data(pamh: *const c_void, name: *const c_char, data: *mut *const c_void) -> c_int;
    fn pam_getenv(pamh: *mut c_void, name: *const c_char) -> *const c_char;
}

/// The password kept between authenticate and open-session: malloc'd, wiped and freed by
/// `forget` when PAM drops it or it's replaced.
#[repr(C)]
struct Kept {
    len: usize,
    bytes: *mut u8,
}

extern "C" fn forget(_pamh: *mut c_void, data: *mut c_void, _status: c_int) {
    if data.is_null() {
        return;
    }
    // SAFETY: data is a Kept that keep() made with malloc, and PAM hands it here once.
    unsafe {
        let kept = data as *mut Kept;
        wipe((*kept).bytes, (*kept).len);
        libc::free((*kept).bytes as *mut c_void);
        libc::free(data);
    }
}

/// Zeroes memory in a way the compiler can't leave out.
fn wipe(p: *mut u8, len: usize) {
    for i in 0..len {
        // SAFETY: p points at len bytes the caller owns.
        unsafe { std::ptr::write_volatile(p.add(i), 0) };
    }
    std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
}

fn item(pamh: *mut c_void, which: c_int) -> Option<&'static [u8]> {
    let mut p: *const c_void = std::ptr::null();
    // SAFETY: pamh is the handle PAM passed in; the item stays valid for the call.
    if unsafe { pam_get_item(pamh, which, &mut p) } != PAM_SUCCESS || p.is_null() {
        return None;
    }
    // SAFETY: string items are NUL-terminated C strings owned by PAM.
    let s = unsafe { CStr::from_ptr(p as *const c_char) }.to_bytes();
    (!s.is_empty() && s.len() <= 4096).then_some(s)
}

fn keep(pamh: *mut c_void, password: &[u8]) {
    // SAFETY: plain allocations, filled before PAM sees them; forget frees them.
    unsafe {
        let bytes = libc::malloc(password.len()) as *mut u8;
        let kept = libc::malloc(std::mem::size_of::<Kept>()) as *mut Kept;
        if bytes.is_null() || kept.is_null() {
            libc::free(bytes as *mut c_void);
            libc::free(kept as *mut c_void);
            return;
        }
        std::ptr::copy_nonoverlapping(password.as_ptr(), bytes, password.len());
        kept.write(Kept { len: password.len(), bytes });
        if pam_set_data(pamh, DATA.as_ptr(), kept as *mut c_void, Some(forget)) != PAM_SUCCESS {
            forget(pamh, kept as *mut c_void, 0);
        }
    }
}

fn kept(pamh: *mut c_void) -> Option<Vec<u8>> {
    let mut p: *const c_void = std::ptr::null();
    // SAFETY: the data under DATA is always a Kept from keep().
    unsafe {
        if pam_get_data(pamh, DATA.as_ptr(), &mut p) != PAM_SUCCESS || p.is_null() {
            return None;
        }
        let k = &*(p as *const Kept);
        Some(std::slice::from_raw_parts(k.bytes, k.len).to_vec())
    }
}

/// Drops the kept password now (PAM calls `forget` on the old data when it's replaced), so it
/// doesn't sit in the login program's memory for the whole session.
fn drop_kept(pamh: *mut c_void) {
    // SAFETY: replacing our own data with nothing.
    unsafe { pam_set_data(pamh, DATA.as_ptr(), std::ptr::null_mut(), None) };
}

fn helper(argc: c_int, argv: *const *const c_char) -> CString {
    for i in 0..argc.max(0) as usize {
        // SAFETY: PAM passes argc NUL-terminated strings.
        let arg = unsafe { CStr::from_ptr(*argv.add(i)) }.to_bytes();
        if let Some(path) = arg.strip_prefix(b"helper=")
            && path.first() == Some(&b'/')
            && let Ok(c) = CString::new(path)
        {
            return c;
        }
    }
    let found = installed(HELPERS).unwrap_or(HELPERS[0]);
    CString::new(found).expect("no NUL in the defaults")
}

/// The first of `paths` that's a program, an executable file.
fn installed<'a>(paths: &[&'a str]) -> Option<&'a str> {
    use std::os::unix::fs::PermissionsExt;
    paths.iter().copied().find(|p| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0))
}

fn env(pamh: *mut c_void, name: &CStr) -> Option<Vec<u8>> {
    // SAFETY: pam_getenv returns a string PAM owns, or NULL.
    let p = unsafe { pam_getenv(pamh, name.as_ptr()) };
    (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) }.to_bytes().to_vec())
}

struct Person {
    uid: libc::uid_t,
    gid: libc::gid_t,
    name: CString,
    home: Vec<u8>,
}

fn person(pamh: *mut c_void) -> Option<Person> {
    let user = item(pamh, PAM_USER)?;
    let name = CString::new(user).ok()?;
    let mut pw: libc::passwd = unsafe { std::mem::zeroed() };
    let mut out: *mut libc::passwd = std::ptr::null_mut();
    let mut buf = vec![0 as c_char; 16384];
    // SAFETY: getpwnam_r writes into pw and buf, both ours and big enough.
    let r = unsafe { libc::getpwnam_r(name.as_ptr(), &mut pw, buf.as_mut_ptr(), buf.len(), &mut out) };
    if r != 0 || out.is_null() || pw.pw_uid == 0 {
        return None;
    }
    // SAFETY: pw_dir points into buf, alive here.
    let home = unsafe { CStr::from_ptr(pw.pw_dir) }.to_bytes().to_vec();
    Some(Person { uid: pw.pw_uid, gid: pw.pw_gid, name, home })
}

/// Runs the helper as the person with `input` on its standard input, and waits for it. Nothing
/// of the login program's is passed on but a few variables: where the person's runtime folder,
/// session bus and own folders are.
fn run(pamh: *mut c_void, person: &Person, program: &CStr, verb: &CStr, input: &[u8]) -> bool {
    // SAFETY: getuid and geteuid can't fail.
    let (ruid, euid) = unsafe { (libc::getuid(), libc::geteuid()) };
    let as_root = euid == 0;
    // Run by someone other than root, only as themselves (a lock screen, a test).
    if !as_root && (ruid != person.uid || euid != person.uid) {
        return false;
    }
    let mut vars: Vec<CString> = Vec::new();
    let home = env(pamh, c"HOME").unwrap_or_else(|| person.home.clone());
    vars.push(CString::new([b"HOME=".as_slice(), &home].concat()).unwrap_or_default());
    vars.push(CString::new([b"USER=".as_slice(), person.name.to_bytes()].concat()).unwrap_or_default());
    vars.push(CString::new([b"LOGNAME=".as_slice(), person.name.to_bytes()].concat()).unwrap_or_default());
    vars.push(c"PATH=/usr/local/bin:/usr/bin:/bin".to_owned());
    let runtime = env(pamh, c"XDG_RUNTIME_DIR").unwrap_or_else(|| format!("/run/user/{}", person.uid).into_bytes());
    vars.push(CString::new([b"XDG_RUNTIME_DIR=".as_slice(), &runtime].concat()).unwrap_or_default());
    for name in [c"DBUS_SESSION_BUS_ADDRESS", c"XDG_DATA_HOME", c"XDG_CONFIG_HOME"] {
        if let Some(v) = env(pamh, name) {
            vars.push(CString::new([name.to_bytes(), b"=", &v].concat()).unwrap_or_default());
        }
    }
    let envp: Vec<*const c_char> = vars.iter().map(|v| v.as_ptr()).chain(std::iter::once(std::ptr::null())).collect();
    let argv = [program.as_ptr(), verb.as_ptr(), std::ptr::null()];
    let mut fds = [0 as c_int; 2];
    // SAFETY: a pipe into a local array.
    if unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
        return false;
    }
    // SAFETY: after fork the child calls only what it needs to become the person and exec
    // (everything it uses was made above), and _exit on any failure.
    let pid = unsafe { libc::fork() };
    if pid == 0 {
        unsafe {
            if libc::dup2(fds[0], 0) != 0 {
                libc::_exit(1);
            }
            let null = libc::open(c"/dev/null".as_ptr(), libc::O_WRONLY);
            if null >= 0 {
                libc::dup2(null, 1);
            }
            libc::close_range(3, u32::MAX, 0);
            if as_root {
                if libc::setgid(person.gid) != 0 || libc::initgroups(person.name.as_ptr(), person.gid) != 0 || libc::setuid(person.uid) != 0 {
                    libc::_exit(1);
                }
                // Make sure there's no way back.
                if libc::setuid(0) == 0 || libc::getuid() != person.uid || libc::geteuid() != person.uid {
                    libc::_exit(1);
                }
            }
            libc::execve(program.as_ptr(), argv.as_ptr(), envp.as_ptr());
            libc::_exit(1);
        }
    }
    // SAFETY: closing our copy of the read end; writing to and closing the write end.
    unsafe { libc::close(fds[0]) };
    if pid < 0 {
        unsafe { libc::close(fds[1]) };
        return false;
    }
    let mut written = 0;
    while written < input.len() {
        // SAFETY: writing from a slice we own. A helper that quits early gives EPIPE, not a
        // signal, as the login program ignores SIGPIPE or we'd have been told so already.
        let n = unsafe { libc::write(fds[1], input[written..].as_ptr() as *const c_void, input.len() - written) };
        if n <= 0 {
            break;
        }
        written += n as usize;
    }
    unsafe { libc::close(fds[1]) };
    let mut status = 0;
    // SAFETY: waiting for our own child; `rivet-lockbox login` returns at once and goes on in a
    // child of its own.
    loop {
        let r = unsafe { libc::waitpid(pid, &mut status, 0) };
        if r == pid || (r < 0 && std::io::Error::last_os_error().raw_os_error() != Some(libc::EINTR)) {
            break;
        }
    }
    libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0
}

fn guarded(f: impl FnOnce() + std::panic::UnwindSafe) -> c_int {
    let _ = std::panic::catch_unwind(f);
    PAM_IGNORE
}

/// Keeps the password the stack was given, for the session step.
#[unsafe(no_mangle)]
pub extern "C" fn pam_sm_authenticate(pamh: *mut c_void, _flags: c_int, _argc: c_int, _argv: *const *const c_char) -> c_int {
    guarded(|| {
        if let Some(password) = item(pamh, PAM_AUTHTOK) {
            keep(pamh, password);
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn pam_sm_setcred(_pamh: *mut c_void, _flags: c_int, _argc: c_int, _argv: *const *const c_char) -> c_int {
    PAM_IGNORE
}

/// Hands the kept password to `rivet-lockbox login`, then drops it.
#[unsafe(no_mangle)]
pub extern "C" fn pam_sm_open_session(pamh: *mut c_void, _flags: c_int, argc: c_int, argv: *const *const c_char) -> c_int {
    guarded(|| {
        let Some(mut password) = kept(pamh) else { return };
        drop_kept(pamh);
        if let Some(person) = person(pamh) {
            run(pamh, &person, &helper(argc, argv), c"login", &password);
        }
        wipe(password.as_mut_ptr(), password.len());
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn pam_sm_close_session(_pamh: *mut c_void, _flags: c_int, _argc: c_int, _argv: *const *const c_char) -> c_int {
    PAM_IGNORE
}

/// On a password change, gives the login collection the new password if the old one opened it.
#[unsafe(no_mangle)]
pub extern "C" fn pam_sm_chauthtok(pamh: *mut c_void, flags: c_int, argc: c_int, argv: *const *const c_char) -> c_int {
    guarded(|| {
        if flags & PAM_PRELIM_CHECK != 0 || flags & PAM_UPDATE_AUTHTOK == 0 {
            return;
        }
        let (Some(old), Some(new)) = (item(pamh, PAM_OLDAUTHTOK), item(pamh, PAM_AUTHTOK)) else { return };
        if old == new || old.contains(&0) || new.contains(&0) {
            return;
        }
        let Some(person) = person(pamh) else { return };
        let mut input = Vec::with_capacity(old.len() + new.len() + 1);
        input.extend_from_slice(old);
        input.push(0);
        input.extend_from_slice(new);
        run(pamh, &person, &helper(argc, argv), c"rewrap", &input);
        wipe(input.as_mut_ptr(), input.len());
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn the_helper_is_found_where_it_was_installed() {
        let dir = std::env::temp_dir().join(format!("pam-rivet-lockbox-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("usr/bin")).unwrap();
        std::fs::create_dir_all(dir.join("usr/local/bin")).unwrap();
        let (usr, local) = (dir.join("usr/bin/rivet-lockbox"), dir.join("usr/local/bin/rivet-lockbox"));
        let (usr, local) = (usr.to_str().unwrap(), local.to_str().unwrap());
        assert_eq!(installed(&[usr, local]), None);
        std::fs::write(local, b"").unwrap();
        assert_eq!(installed(&[usr, local]), None, "not executable");
        std::fs::set_permissions(local, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(installed(&[usr, local]), Some(local));
        std::fs::write(usr, b"").unwrap();
        std::fs::set_permissions(usr, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(installed(&[usr, local]), Some(usr));
        assert_eq!(HELPERS, ["/usr/bin/rivet-lockbox", "/usr/local/bin/rivet-lockbox"]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
