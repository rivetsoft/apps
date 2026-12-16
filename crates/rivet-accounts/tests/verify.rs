//! An app password checked against stand-in IMAP and CalDAV servers on this computer before the
//! account is kept.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;

use rivet_accounts::Service;
use rivet_accounts::hosts::{ICLOUD, OTHER};
use rivet_accounts::passwords::PasswordAccount;
use rivet_accounts::verify;

const RIGHT: &str = "abcd efgh ijkl mnop";

/// An IMAP server that takes one user's app password: LOGIN, NOOP and LOGOUT.
fn fake_imap() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in l.incoming().flatten() {
            let mut w = stream.try_clone().unwrap();
            let mut r = BufReader::new(stream);
            let _ = w.write_all(b"* OK fake IMAP ready\r\n");
            let mut line = String::new();
            while r.read_line(&mut line).unwrap_or(0) > 0 {
                let (tag, rest) = line.trim_end().split_once(' ').unwrap_or(("*", ""));
                let up = rest.to_ascii_uppercase();
                let reply = if up.starts_with("CAPABILITY") {
                    format!("* CAPABILITY IMAP4rev1\r\n{tag} OK done\r\n")
                } else if up.starts_with("LOGIN") {
                    if rest.contains(&format!("\"{RIGHT}\"")) { format!("{tag} OK signed in\r\n") } else { format!("{tag} NO [AUTHENTICATIONFAILED] wrong password\r\n") }
                } else if up.starts_with("LOGOUT") {
                    format!("* BYE\r\n{tag} OK bye\r\n")
                } else {
                    format!("{tag} OK done\r\n")
                };
                let _ = w.write_all(reply.as_bytes());
                if up.starts_with("LOGOUT") {
                    break;
                }
                line.clear();
            }
        }
    });
    port
}

/// A CalDAV server that answers PROPFIND for one user and turns down the rest.
fn fake_dav(user: &'static str) -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in l.incoming().flatten() {
            let mut w = stream.try_clone().unwrap();
            let mut r = BufReader::new(stream);
            let (mut auth, mut len, mut line) = (String::new(), 0usize, String::new());
            while r.read_line(&mut line).unwrap_or(0) > 0 && line != "\r\n" {
                let l = line.to_ascii_lowercase();
                if let Some(v) = l.strip_prefix("authorization: basic ") {
                    auth = line.trim_end()[21..].to_string();
                    let _ = v;
                }
                if let Some(v) = l.strip_prefix("content-length: ") {
                    len = v.trim().parse().unwrap_or(0);
                }
                line.clear();
            }
            let mut body = vec![0; len];
            let _ = r.read_exact(&mut body);
            let ok = auth == b64(&format!("{user}:{RIGHT}"));
            let resp = if ok {
                let b = "<?xml version=\"1.0\"?><d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/</d:href></d:response></d:multistatus>";
                format!("HTTP/1.1 207 Multi-Status\r\nContent-Type: application/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{b}", b.len())
            } else {
                "HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"fake\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
            };
            let _ = w.write_all(resp.as_bytes());
        }
    });
    port
}

fn b64(s: &str) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in s.as_bytes().chunks(3) {
        let n = c.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

#[test]
fn an_app_password_is_checked_over_imap() {
    let port = fake_imap();
    let mut a = PasswordAccount::at(&ICLOUD, "rivet@icloud.com");
    a.imap = format!("127.0.0.1:{port}:plain");
    assert_eq!(verify::check(&a, RIGHT, Some(Service::Mail)), Ok(()));
    let e = verify::check(&a, "my usual password", Some(Service::Mail)).unwrap_err();
    assert!(e.contains("iCloud turned down the password") && e.contains("app password"), "{e}");
}

#[test]
fn an_app_password_is_checked_over_caldav() {
    let port = fake_dav("rivet@icloud.com");
    let mut a = PasswordAccount::at(&ICLOUD, "rivet@icloud.com");
    a.caldav = format!("http://127.0.0.1:{port}/");
    assert_eq!(verify::check(&a, RIGHT, Some(Service::Calendar)), Ok(()));
    let e = verify::check(&a, "wrong", Some(Service::Calendar)).unwrap_err();
    assert!(e.contains("iCloud turned down"), "{e}");
    let mut other = PasswordAccount::at(&OTHER, "sam");
    other.carddav = format!("http://127.0.0.1:{port}/");
    assert!(verify::check(&other, RIGHT, Some(Service::Contacts)).unwrap_err().contains("user name or password"));
}
