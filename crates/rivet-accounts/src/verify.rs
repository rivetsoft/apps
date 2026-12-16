//! Checking a password account before it's kept: one request to the server it's for, so a
//! mistyped app password is caught in the setup, not at the first sync. CalDAV and CardDAV are
//! asked who's signed in (PROPFIND); IMAP is signed in to and left. Both through curl, with the
//! password on its input.

use std::io::Write;
use std::process::{Command, Stdio};

use crate::http::{Login, request};
use crate::oauth::Service;
use crate::passwords::{PasswordAccount, mail_server};

/// What the server said about the password: wrong, or couldn't be reached.
fn turned_down(a: &PasswordAccount) -> String {
    let h = a.host();
    if h.app_password.is_some() { format!("{} turned down the password. Check it, or make a new app password.", h.name) } else { "The server turned down the user name or password.".into() }
}

/// Check the password against the server `service`'s app uses, or, for the Online Accounts page (none),
/// the first server the account has.
pub fn check(a: &PasswordAccount, password: &str, service: Option<Service>) -> Result<(), String> {
    let dav = match service {
        Some(Service::Calendar) => Some(&a.caldav),
        Some(Service::Contacts) => Some(&a.carddav),
        Some(_) => None,
        None => [&a.caldav, &a.carddav].into_iter().find(|u| !u.is_empty()).filter(|_| a.imap.is_empty()),
    };
    match dav {
        Some(url) if !url.is_empty() => dav_check(a, url, password),
        Some(_) => Err("Enter the server's address.".into()),
        None => imap_check(a, password),
    }
}

fn dav_check(a: &PasswordAccount, url: &str, password: &str) -> Result<(), String> {
    let url = if url.contains("://") { url.to_string() } else { format!("https://{url}") };
    let body = r#"<?xml version="1.0" encoding="utf-8"?><propfind xmlns="DAV:"><prop><current-user-principal/></prop></propfind>"#;
    let login = Login { user: a.user.clone(), pass: password.to_string(), ..Default::default() };
    let r = request("PROPFIND", &url, &login, &[("Depth", "0"), ("Content-Type", "application/xml; charset=utf-8")], Some(body))?;
    match r.status {
        200..=299 => Ok(()),
        401 | 403 => Err(turned_down(a)),
        s => Err(format!("The server answered {s}. Check its address.")),
    }
}

/// Sign in to the IMAP server and leave. curl says 67 when the login is turned down.
fn imap_check(a: &PasswordAccount, password: &str) -> Result<(), String> {
    let (host, port, security) = mail_server(&a.imap).ok_or("Enter the incoming mail server.")?;
    let scheme = if security == "tls" { "imaps" } else { "imap" };
    let mut cfg = format!("url = {}\nrequest = \"NOOP\"\nsilent\nshow-error\nmax-time = 30\nproto = \"=imap,imaps\"\n", crate::http::quoted(&format!("{scheme}://{host}:{port}/")));
    if security == "starttls" {
        cfg.push_str("ssl-reqd\n");
    }
    cfg.push_str(&format!("user = {}\n", crate::http::quoted(&format!("{}:{}", a.user, password))));
    let mut child = Command::new("curl").args(["-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().map_err(|_| "Reaching the server needs curl, which isn't installed.".to_string())?;
    child.stdin.take().ok_or("no input")?.write_all(cfg.as_bytes()).map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    match out.status.code() {
        Some(0) => Ok(()),
        Some(67) => Err(turned_down(a)),
        _ => {
            let why = String::from_utf8_lossy(&out.stderr);
            Err(format!("Couldn't reach {host}. Check the server and your connection ({}).", why.trim().trim_start_matches("curl: ")))
        }
    }
}
