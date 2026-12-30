//! The two things the PAM module runs as the person: `login`, which takes the login password at
//! sign-in and hands it to the keyring, and `rewrap`, which gives the login collection the new
//! password when the login password changes. Both read the passwords from standard input, never
//! from arguments or the environment, and both fail quietly: a login or a password change goes
//! ahead whatever happens here.

use crate::keyring::{LOGIN, now, open_with_password};
use crate::service::{OWN_NAME, OWN_PATH, read_password};
use rivet_lockbox_store::{Collection, Error, Sealed, Store, seal};
use std::io::Read;
use std::os::fd::{AsFd, OwnedFd};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// How long the password waits for the keyring to come up on the session bus.
const WAIT: Duration = Duration::from_secs(60);

fn stdin() -> Option<OwnedFd> {
    std::io::stdin().as_fd().try_clone_to_owned().ok()
}

/// At sign-in: makes the login collection with this password if there isn't one, checks the
/// password opens it if there is, and hands it to the keyring over the session bus. Returns at
/// once, so the login isn't held up: the rest happens in a child of its own.
pub fn login(data: std::path::PathBuf) -> Result<(), String> {
    let password = stdin().and_then(read_password).ok_or("no password on standard input")?;
    // SAFETY: fork with no threads of our own running yet; the parent only returns.
    match unsafe { libc::fork() } {
        -1 => return Err("can't start the hand-off".into()),
        0 => {}
        _ => return Ok(()),
    }
    // SAFETY: setsid in the child, which leaves the PAM program's session.
    unsafe { libc::setsid() };
    let store = Store::open(data).map_err(|e| e.to_string())?;
    {
        let guard = store.lock().map_err(|e| e.to_string())?;
        if store.read(LOGIN).map_err(|e| e.to_string())?.is_none() {
            let (bytes, _) = seal(&Collection::new("Login", now()), &password).map_err(|e| e.to_string())?;
            store.write(&guard, LOGIN, &bytes).map_err(|e| e.to_string())?;
        } else {
            drop(guard);
            match open_with_password(&store, LOGIN, &password) {
                Ok(_) => {}
                // The keyring has a password of its own: it stays locked until it's asked for.
                Err(crate::keyring::Fail::WrongPassword) => return Ok(()),
                Err(e) => return Err(e.to_string()),
            }
        }
    }
    zbus::block_on(hand_over(&password))
}

async fn hand_over(password: &[u8]) -> Result<(), String> {
    let start = Instant::now();
    loop {
        if let Ok(conn) = zbus::Connection::session().await
            && let Ok(proxy) = zbus::Proxy::new(&conn, OWN_NAME, OWN_PATH, OWN_NAME).await
        {
            let (read, mut write) = std::io::pipe().map_err(|e| e.to_string())?;
            std::io::Write::write_all(&mut write, password).map_err(|e| e.to_string())?;
            drop(write);
            let fd = zbus::zvariant::OwnedFd::from(OwnedFd::from(read));
            if let Ok(unlocked) = proxy.call::<_, _, bool>("UnlockWithPassword", &(fd,)).await {
                return if unlocked { Ok(()) } else { Err("the keyring didn't take the login password".into()) };
            }
        }
        if start.elapsed() > WAIT {
            return Err("the keyring didn't come up on the session bus".into());
        }
        async_io::Timer::after(Duration::from_secs(1)).await;
    }
}

/// When the login password changes: the old and new passwords on standard input, separated by
/// a zero byte. The login collection takes the new one if the old one opens it.
pub fn rewrap(data: std::path::PathBuf) -> Result<(), String> {
    let mut input = Zeroizing::new(Vec::with_capacity(8194));
    std::io::stdin().take(8194).read_to_end(&mut input).map_err(|e| e.to_string())?;
    let at = input.iter().position(|b| *b == 0).ok_or("expected the old and new passwords")?;
    let (old, new) = (&input[..at], &input[at + 1..]);
    if old.is_empty() || new.is_empty() || old.len() > 4096 || new.len() > 4096 {
        return Err("expected the old and new passwords".into());
    }
    let store = Store::open(data).map_err(|e| e.to_string())?;
    let guard = store.lock().map_err(|e| e.to_string())?;
    let Some(bytes) = store.read(LOGIN).map_err(|e| e.to_string())? else { return Ok(()) };
    let sealed = Sealed::parse(&bytes).map_err(|e| e.to_string())?;
    match sealed.rewrap(old, new) {
        Ok(bytes) => store.replace(&guard, LOGIN, &bytes).map_err(|e| e.to_string()),
        Err(Error::WrongPassword) => Err("the keyring's password isn't the old login password, so it stays as it was".into()),
        Err(e) => Err(e.to_string()),
    }
}
