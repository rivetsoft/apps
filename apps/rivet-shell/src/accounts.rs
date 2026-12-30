//! The people who use the computer, through AccountsService (which asks polkit, and polkit the
//! person through the shell), and the person's own password, through `passwd`.

use std::io::Write;
use std::process::{Command, Stdio};

use rivet_i18n::t;
use zbus::blocking::Connection;
use zbus::zvariant::OwnedObjectPath;

use crate::sysbus::{call, connect, property, there};

const NAME: &str = "org.freedesktop.Accounts";
const PATH: &str = "/org/freedesktop/Accounts";
const USER: &str = "org.freedesktop.Accounts.User";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct User {
    pub uid: u32,
    pub login: String,
    pub full_name: String,
    pub admin: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Accounts {
    /// None without AccountsService.
    pub me: Option<User>,
    /// Everyone else who is a person; only read for an administrator.
    pub others: Vec<User>,
}

/// The people in a `passwd` file: ordinary user numbers, with a shell to sign in to.
fn people(passwd: &str) -> Vec<(u32, String)> {
    passwd
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split(':').collect();
            let uid: u32 = f.get(2)?.parse().ok()?;
            let shell = f.get(6)?;
            ((1000..60000).contains(&uid) && !shell.ends_with("nologin") && !shell.ends_with("/false")).then(|| (uid, f[0].to_string()))
        })
        .collect()
}

fn path_of(conn: &Connection, uid: u32) -> Result<OwnedObjectPath, String> {
    call(conn, NAME, PATH, NAME, "FindUserById", &(i64::from(uid),))?.body().deserialize().map_err(|e| e.to_string())
}

fn user(conn: &Connection, uid: u32) -> Result<User, String> {
    let path = path_of(conn, uid)?;
    let path = path.as_str();
    Ok(User { uid, login: property(conn, NAME, path, USER, "UserName")?, full_name: property(conn, NAME, path, USER, "RealName")?, admin: property::<i32>(conn, NAME, path, USER, "AccountType")? == 1 })
}

fn own_uid() -> u32 {
    // SAFETY: getuid only returns a number.
    unsafe { libc::getuid() }
}

pub fn read() -> Result<Accounts, String> {
    if !there(NAME) {
        return Ok(Accounts::default());
    }
    let conn = connect()?;
    let me = user(&conn, own_uid())?;
    let others = if me.admin {
        let passwd = std::fs::read_to_string("/etc/passwd").map_err(|e| e.to_string())?;
        people(&passwd).into_iter().filter(|(uid, _)| *uid != me.uid).filter_map(|(uid, _)| user(&conn, uid).ok()).collect()
    } else {
        Vec::new()
    };
    Ok(Accounts { me: Some(me), others })
}

fn on_user<B>(uid: u32, method: &str, body: &B) -> Result<(), String>
where
    B: zbus::export::serde::ser::Serialize + zbus::zvariant::DynamicType,
{
    let conn = connect()?;
    let path = path_of(&conn, uid)?;
    call(&conn, NAME, path.as_str(), USER, method, body).map(|_| ())
}

pub fn set_own_name(name: &str) -> Result<(), String> {
    on_user(own_uid(), "SetRealName", &(name,))
}

/// Give the person's picture (or none) to login screens that read AccountsService's.
pub fn set_own_picture(path: Option<&std::path::Path>) -> Result<(), String> {
    if !there(NAME) {
        return Ok(());
    }
    on_user(own_uid(), "SetIconFile", &(path.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),))
}

pub fn set_admin(uid: u32, admin: bool) -> Result<(), String> {
    on_user(uid, "SetAccountType", &(i32::from(admin),))
}

pub fn remove(uid: u32, files: bool) -> Result<(), String> {
    call(&connect()?, NAME, PATH, NAME, "DeleteUser", &(i64::from(uid), files)).map(|_| ())
}

/// A username suggested from a full name: its first word, as Linux allows it.
pub fn login_from(full_name: &str) -> String {
    let word = full_name.split_whitespace().next().unwrap_or_default();
    word.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).skip_while(char::is_ascii_digit).take(32).collect()
}

pub fn login_allowed(login: &str) -> bool {
    login.len() <= 32 && login.starts_with(|c: char| c.is_ascii_lowercase() || c == '_') && login.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

/// Give a program its input and take what it says.
fn fed(program: &str, args: &[&str], input: &str) -> Result<std::process::Output, String> {
    let mut child = Command::new(program).args(args).env("LC_ALL", "C").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        // A program that stops before reading it all says why itself.
        let _ = stdin.write_all(input.as_bytes());
    }
    child.wait_with_output().map_err(|e| e.to_string())
}

/// A password as the system keeps it (SHA-512 crypt).
fn hashed(password: &str) -> Result<String, String> {
    let out = fed("openssl", &["passwd", "-6", "-stdin"], &format!("{password}\n"))?;
    let hash = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() && hash.starts_with("$6$") { Ok(hash) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
}

/// A new account with its password. An account that can't be given one isn't kept.
pub fn add(full_name: &str, login: &str, password: &str, admin: bool) -> Result<(), String> {
    let hash = hashed(password)?;
    let conn = connect()?;
    let path: OwnedObjectPath = call(&conn, NAME, PATH, NAME, "CreateUser", &(login, full_name, i32::from(admin)))?.body().deserialize().map_err(|e| e.to_string())?;
    let set = call(&conn, NAME, path.as_str(), USER, "SetPassword", &(hash.as_str(), ""));
    if let Err(e) = set {
        if let Ok(uid) = property::<u64>(&conn, NAME, path.as_str(), USER, "Uid") {
            let _ = call(&conn, NAME, PATH, NAME, "DeleteUser", &(uid as i64, true));
        }
        return Err(e);
    }
    Ok(())
}

pub fn can_add() -> bool {
    crate::browser::on_path("openssl").is_some()
}

pub fn can_change_password() -> bool {
    crate::browser::on_path("passwd").is_some()
}

/// What `passwd` said went wrong, in the person's words where it's the usual thing.
fn password_refusal(said: &str) -> String {
    if said.contains("Authentication failure") || said.contains("Authentication token manipulation") && !said.contains("New password") {
        return t!("accounts-wrong-password").to_string();
    }
    let why = said.lines().map(|l| l.rsplit("password: ").next().unwrap_or(l).trim()).find(|l| l.starts_with("BAD PASSWORD") || l.contains("too short") || l.contains("unchanged"));
    why.map_or_else(|| t!("accounts-password-not-changed").to_string(), str::to_string)
}

/// Change the person's own password; `passwd` checks the current one.
pub fn change_password(current: &str, new: &str) -> Result<(), String> {
    let out = fed("passwd", &[], &format!("{current}\n{new}\n{new}\n"))?;
    if out.status.success() { Ok(()) } else { Err(password_refusal(&String::from_utf8_lossy(&out.stderr))) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_people_are_listed() {
        let passwd = "root:x:0:0::/root:/bin/bash\nsam:x:1000:1000:Sam:/home/sam:/bin/zsh\nsvc:x:1001:1001::/var/lib/svc:/usr/bin/nologin\nnobody:x:65534:65534::/:/usr/bin/nologin\nkid:x:1002:1002::/home/kid:/bin/fish\n";
        assert_eq!(people(passwd), [(1000, "sam".to_string()), (1002, "kid".to_string())]);
    }

    #[test]
    fn a_username_comes_from_the_first_name() {
        assert_eq!(login_from("Sam Rivers"), "sam");
        assert_eq!(login_from("2nd User"), "nd");
        assert!(login_allowed("sam_r-2"));
        for bad in ["", "Sam", "2sam", "-s", "sam rivers", "s:x"] {
            assert!(!login_allowed(bad), "{bad}");
        }
    }

    #[test]
    fn passwd_refusals_are_told_apart() {
        assert_eq!(password_refusal("Current password: passwd: Authentication failure\n"), t!("accounts-wrong-password"));
        assert_eq!(password_refusal("New password: BAD PASSWORD: it is too short\n"), "BAD PASSWORD: it is too short");
    }
}
