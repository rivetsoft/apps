//! An account added once is used by every app: an app password added in Calendar shows up in
//! Mail and Contacts, which use it with no password of their own, and removing it on the Accounts
//! page removes it from all three, each letting go of its copy. Against a stand-in CalDAV and
//! CardDAV server on this computer, with the shared files and a stand-in keyring in a folder of
//! their own. One test, so the environment is set before anything reads it.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;

use rivet_accounts::hosts::FASTMAIL;
use rivet_accounts::passwords::{self, PasswordAccount};
use rivet_accounts::{Service, store, verify};

const PASSWORD: &str = "abcd efgh ijkl mnop";

/// A server with one calendar and one address book for one user and password.
fn fake_dav() -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/dav/", l.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in l.incoming().flatten() {
            let mut w = stream.try_clone().unwrap();
            let mut r = BufReader::new(stream);
            let (mut auth, mut len, mut line) = (String::new(), 0usize, String::new());
            while r.read_line(&mut line).unwrap_or(0) > 0 && line != "\r\n" {
                let lower = line.to_ascii_lowercase();
                if lower.starts_with("authorization: basic ") {
                    auth = line.trim_end()[21..].to_string();
                }
                if let Some(v) = lower.strip_prefix("content-length: ") {
                    len = v.trim().parse().unwrap_or(0);
                }
                line.clear();
            }
            let mut body = vec![0; len];
            let _ = r.read_exact(&mut body);
            let ok = auth == b64(&format!("sam@fastmail.com:{PASSWORD}"));
            let resp = if ok {
                let b = r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:a="urn:ietf:params:xml:ns:carddav"><d:response><d:href>/dav/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response><d:response><d:href>/dav/personal/</d:href><d:propstat><d:prop><d:displayname>Personal</d:displayname><d:resourcetype><d:collection/><c:calendar/></d:resourcetype></d:prop></d:propstat></d:response><d:response><d:href>/dav/contacts/</d:href><d:propstat><d:prop><d:displayname>Contacts</d:displayname><d:resourcetype><d:collection/><a:addressbook/></d:resourcetype></d:prop></d:propstat></d:response></d:multistatus>"#;
                format!("HTTP/1.1 207 Multi-Status\r\nContent-Type: application/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{b}", b.len())
            } else {
                "HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
            };
            let _ = w.write_all(resp.as_bytes());
        }
    });
    url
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
fn an_account_added_in_calendar_is_used_by_mail_and_contacts_and_removed_from_all() {
    let dir = std::env::temp_dir().join(format!("rivet-shared-accounts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: the only test in this binary, before any thread reads the environment.
    unsafe {
        for (k, v) in [("XDG_CONFIG_HOME", "config"), ("XDG_DATA_HOME", "data"), ("XDG_CACHE_HOME", "cache"), ("RIVET_ACCOUNTS_DIR", "accounts"), ("RIVET_TEST_KEYRING", "keyring")] {
            std::env::set_var(k, dir.join(v));
        }
    }
    let url = fake_dav();
    let (calendars, books) = (dir.join("calendars"), dir.join("books"));

    // Calendar adds a Fastmail account with an app password, checked with the server first.
    let mut fm = PasswordAccount::at(&FASTMAIL, "sam@fastmail.com");
    (fm.caldav, fm.carddav) = (url.clone(), url.clone());
    assert!(verify::check(&fm, "my usual password", Some(Service::Calendar)).unwrap_err().contains("Fastmail turned down the password"));
    verify::check(&fm, PASSWORD, Some(Service::Calendar)).unwrap();
    let kept = passwords::keep(&fm, PASSWORD, Some(Service::Calendar)).unwrap();
    let dirs = rivet_cal::caldav::add_shared(&calendars, &kept, "").unwrap();
    assert_eq!(dirs.len(), 1);
    let cal = rivet_cal::caldav::accounts();
    assert_eq!(cal[0].shared, kept.id);
    assert_eq!(rivet_cal::caldav::login_for(&cal[0]).unwrap().pass, PASSWORD, "Calendar keeps no password of its own");

    // Mail finds it, set up already, and signs in with the same password.
    let for_mail = store::usable(Service::Mail);
    let e = for_mail.iter().find(|e| e.id == kept.id).expect("Mail sees the account Calendar added");
    let rivet_accounts::store::Kind::Password(p) = &e.kind else { panic!("a password account") };
    let p = passwords::adopt(&p.id, Service::Mail).unwrap();
    rivet_mailbox::account::add(rivet_mailbox::account::from_shared(&p, "Sam"), None).unwrap();
    let mail = rivet_mailbox::account::list();
    assert_eq!((mail[0].email.as_str(), mail[0].imap.host.as_str()), ("sam@fastmail.com", "imap.fastmail.com"));
    match mail[0].credential().unwrap() {
        rivet_mailbox::account::Credential::Password { user, pass } => assert_eq!((user.as_str(), pass.as_str()), ("sam@fastmail.com", PASSWORD)),
        other => panic!("{other:?}"),
    }

    // So does Contacts.
    let for_contacts = store::usable(Service::Contacts);
    let e = for_contacts.iter().find(|e| e.id == kept.id).expect("Contacts sees it too");
    let made = rivet_card::sync::add_existing(&books, e, &AtomicBool::new(false)).unwrap();
    assert_eq!(made.len(), 1);
    let card = rivet_card::accounts::accounts();
    assert_eq!(rivet_card::sync::login_for(&card[0]).unwrap().pass, PASSWORD);
    let entry = store::find(&kept.id).unwrap();
    assert_eq!(entry.apps(), &[Service::Calendar, Service::Mail, Service::Contacts], "the Online Accounts page names every app using it");

    // Removed on the Online Accounts page: every app lets go of it, its copies here go, the password too.
    store::remove(&kept.id).unwrap();
    assert_eq!(rivet_cal::caldav::let_go_of_removed(&calendars), vec!["sam@fastmail.com".to_string()]);
    assert!(rivet_cal::caldav::accounts().is_empty());
    assert!(!dirs[0].exists(), "its calendar went to the Trash");
    assert_eq!(rivet_mailbox::account::let_go_of_removed(), vec!["sam@fastmail.com".to_string()]);
    assert!(rivet_mailbox::account::list().is_empty());
    assert_eq!(rivet_card::sync::let_go_of_removed(&books).len(), 1);
    assert!(rivet_card::accounts::accounts().is_empty());
    assert_eq!(passwords::password(&kept.id), None);
    assert!(store::all().is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}
